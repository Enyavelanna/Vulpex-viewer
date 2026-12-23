//! Who the tactical traffic is taken from and who it goes to: the pings, the
//! answers to them and the parts of the marker sets, as the worn bridge
//! relays them (`vulpex/app_hooks.rs` hands them over and sends what comes
//! out). The bridge names the sender; nothing in a message is trusted for it.
//!
//! A resident hostile by name is never listened to for a set nor sent
//! anything new, even inside the worn group. Marker sets come from and go to
//! the teammates and the worn group only; pings, the friendly residents
//! (`sides`) too.
use super::{
    pings::{Action, Message, ShareState},
    sides::AUDIENCE,
    tactical::Settings,
    transfer::Chunk,
};
use crate::world::group_data::GroupData;
use base64::{Engine, engine::general_purpose::STANDARD};
use std::{
    collections::BTreeSet,
    time::{Duration, Instant},
};
use uuid::Uuid;

/// The largest message, and what it is once in base64. The bridge's own
/// bounds (`aurora_net::bridge::query::Query::Tactical`).
const MESSAGE_BYTES: usize = 480;
const PAYLOAD_BYTES: usize = 640;
/// A bridge query holds this many characters: the payload, and 37 for each
/// of at most 16 residents.
const QUERY_CHARS: usize = 700;
const TARGET_CHARS: usize = 37;
const QUERY_TARGETS: usize = 16;
/// The residents one message may go to.
const MAX_RECIPIENTS: usize = 512;
/// The pace of a set's parts.
const SET_PERIOD: Duration = Duration::from_millis(100);

/// Who is around the settings' own lists, as the world knows them now.
pub(crate) struct Peers<'a> {
    pub me: Uuid,
    /// The worn group, once its member list is whole; None when it does not
    /// count (`Sides::active_group`) or is still loading.
    pub group: Option<&'a GroupData>,
    /// Everyone who counts as friendly (`Sides::resolve`).
    pub friendly: &'a BTreeSet<Uuid>,
    /// `friendly` is whole: no group list is still loading.
    pub friendly_ready: bool,
    /// Who is in our region (`sides::in_region`): the bridges speak within
    /// a region, so nobody else could be reached.
    pub here: &'a BTreeSet<Uuid>,
}

/// One query for the bridge.
#[derive(Debug, PartialEq)]
pub(crate) struct Packet {
    pub targets: Vec<Uuid>,
    pub payload: String,
}

/// What a message is, and so who it goes to.
enum Kind {
    /// Our ping: the friendly residents, when they are the audience.
    Place(Uuid),
    /// An answer to a ping or its cancellation: those who hold it, whatever
    /// the audience has become since.
    Control(Vec<Uuid>),
    /// A part of a marker set.
    Set,
}

impl Settings {
    /// A message the bridge relayed from `sender`.
    pub fn receive(&mut self, sender: Uuid, payload: &str, peers: &Peers<'_>, now: Instant) {
        if !self.available() || !self.receiving() || payload.len() > PAYLOAD_BYTES {
            return;
        }
        let selected = !self.sides.hostile.contains(&sender)
            && (self.recipients.get(&sender) == Some(&true) || peers.group.is_some_and(|g| g.members.contains_key(&sender)));
        let friendly = peers.friendly.contains(&sender);
        let pings = &self.session.pings;
        if !selected
            && !friendly
            && !pings
                .iter()
                .any(|p| p.sender == sender || p.own() && p.recipients.contains(&sender))
        {
            return;
        }
        let Ok(bytes) = STANDARD.decode(payload) else {
            self.session.share_error = true;
            return;
        };
        if let Ok(message) = serde_json::from_slice::<Message>(&bytes) {
            let participant = match &message.action {
                Action::Place { .. } => false,
                Action::Acknowledge { id } => pings
                    .iter()
                    .any(|p| p.own() && p.marker.id == *id && p.recipients.contains(&sender)),
                Action::Cancel { id } | Action::Contact { id } => pings.iter().any(|p| p.sender == sender && p.marker.id == *id),
            };
            if selected || friendly || participant {
                self.accept_ping(sender, message, now);
            }
        } else if selected {
            let taken = serde_json::from_slice::<Chunk>(&bytes).is_ok_and(|chunk| self.session.inbox.accept(sender, chunk, now).is_ok());
            self.session.share_error |= !taken;
        }
    }

    /// What goes out now: at most one of our pings, one answer and one part
    /// of a set. `connected`: a worn bridge can send it; without one,
    /// everything waits.
    pub fn send(&mut self, peers: &Peers<'_>, connected: bool, now: Instant) -> Vec<Packet> {
        if !self.available() || !self.may_send() {
            self.session.stop_sharing();
            return Vec::new();
        }
        if !connected {
            return Vec::new();
        }
        let mut messages = Vec::new();
        let ready = self.ping_audience != AUDIENCE || peers.friendly_ready;
        if ready && !self.session.outgoing.is_empty() {
            let (marker, kind) = self.session.outgoing.remove(0);
            // cancelled or expired while it waited
            if self.session.pings.iter().any(|p| p.marker.id == marker.id) {
                let id = marker.id;
                let position = marker.position;
                match serde_json::to_vec(&Message::new(Action::Place { id, position, kind })) {
                    Ok(bytes) if marker.valid() && bytes.len() <= MESSAGE_BYTES => messages.push((bytes, Kind::Place(id))),
                    _ => self.session.share_error = true,
                }
            }
        }
        if let Some(control) = self.session.ping_controls.pop_front()
            && let Ok(bytes) = serde_json::to_vec(&control.message)
        {
            messages.push((bytes, Kind::Control(control.targets)));
        }
        let paced = self
            .session
            .last_set_send
            .is_none_or(|at| now.saturating_duration_since(at) >= SET_PERIOD);
        if (!self.sides.active_group || peers.group.is_some())
            && paced
            && let Some(chunk) = self.session.set_outgoing.pop_front()
        {
            self.session.last_set_send = Some(now);
            messages.push((chunk.into_bytes(), Kind::Set));
        }
        let mut packets = Vec::new();
        for (bytes, kind) in messages {
            if bytes.len() > MESSAGE_BYTES {
                self.session.share_error = true;
                continue;
            }
            let targets = match &kind {
                Kind::Place(_) => self.ping_targets(peers),
                Kind::Control(targets) => targets.clone(),
                Kind::Set => self.set_targets(peers),
            };
            let deliverable = !targets.is_empty() && targets.len() <= MAX_RECIPIENTS;
            if let Kind::Place(id) = kind
                && let Some(own) = self.session.pings.iter_mut().find(|p| p.own() && p.marker.id == id)
            {
                (own.recipients, own.sharing) = if deliverable {
                    (targets.iter().copied().collect(), ShareState::Attempted)
                } else if targets.is_empty() {
                    (BTreeSet::new(), ShareState::Local)
                } else {
                    (BTreeSet::new(), ShareState::Failed)
                };
                // no friend in the region: the ping is ours alone, which is no error
                if targets.is_empty() {
                    continue;
                }
            }
            if !deliverable {
                self.session.share_error = true;
                if matches!(kind, Kind::Set) {
                    self.session.set_outgoing.clear();
                }
                continue;
            }
            let payload = STANDARD.encode(bytes);
            let batch = ((QUERY_CHARS - payload.len()) / TARGET_CHARS).clamp(1, QUERY_TARGETS);
            packets.extend(targets.chunks(batch).map(|targets| Packet {
                targets: targets.to_vec(),
                payload: payload.clone(),
            }));
        }
        packets
    }

    fn ping_targets(&self, peers: &Peers<'_>) -> Vec<Uuid> {
        if self.ping_audience != AUDIENCE {
            return Vec::new();
        }
        self.reachable(peers, peers.friendly.iter().copied())
    }

    fn set_targets(&self, peers: &Peers<'_>) -> Vec<Uuid> {
        let teammates = self.recipients.iter().filter(|(_, on)| **on).map(|(id, _)| *id);
        let members = peers.group.into_iter().flat_map(|g| g.members.keys().copied());
        self.reachable(peers, teammates.chain(members))
    }

    /// `ids` in our region, each once, without ourselves nor those hostile
    /// by name.
    fn reachable(&self, peers: &Peers<'_>, ids: impl Iterator<Item = Uuid>) -> Vec<Uuid> {
        ids.filter(|id| *id != peers.me && peers.here.contains(id) && !self.sides.hostile.contains(id))
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::super::{sets::SetFile, sides::Stance, tactical::Layer, transfer};
    use super::*;

    fn id(n: u128) -> Uuid {
        Uuid::from_u128(n)
    }

    fn member(id: Uuid) -> aurora_net::groups::GroupMember {
        aurora_net::groups::GroupMember {
            id,
            contribution: 0,
            powers: 0,
            title: String::new(),
            last_seen: aurora_net::groups::LastSeen::Online,
            is_owner: false,
        }
    }

    fn group(members: impl IntoIterator<Item = u128>) -> GroupData {
        let mut group = GroupData::default();
        group.members = members.into_iter().map(|n| (id(n), member(id(n)))).collect();
        group.members_complete = true;
        group
    }

    /// The peers, with residents 1 to 999 in the region.
    fn peers<'a>(friendly: &'a BTreeSet<Uuid>, group: Option<&'a GroupData>) -> Peers<'a> {
        static HERE: std::sync::LazyLock<BTreeSet<Uuid>> = std::sync::LazyLock::new(|| (1..1000).map(id).collect());
        Peers {
            here: &HERE,
            me: id(1),
            group,
            friendly,
            friendly_ready: true,
        }
    }

    fn sharing() -> Settings {
        let mut cfg = Settings {
            pings_enabled: true,
            share: true,
            ping_audience: AUDIENCE,
            ..Settings::default()
        };
        cfg.sides.active_group = false;
        cfg
    }

    fn place(ping: u128) -> String {
        let action = Action::Place {
            id: id(ping),
            position: [1.0, 2.0, 3.0],
            kind: 0,
        };
        STANDARD.encode(serde_json::to_vec(&Message::new(action)).expect("message"))
    }

    fn set_part() -> String {
        let file = SetFile::new("Attack".into(), Layer::defaults(), Vec::new());
        let part = transfer::encode(&file).expect("parts").remove(0);
        STANDARD.encode(part)
    }

    #[test]
    fn a_ping_is_taken_from_a_friendly_resident_and_not_from_a_stranger() {
        let friendly = BTreeSet::from([id(2)]);
        let now = Instant::now();
        let mut cfg = sharing();
        cfg.receive(id(3), &place(30), &peers(&friendly, None), now);
        assert!(cfg.session.pings.is_empty(), "a stranger");
        cfg.receive(id(2), &place(20), &peers(&friendly, None), now);
        assert_eq!(cfg.session.pings.len(), 1);
        assert_eq!(cfg.session.pings[0].sender, id(2), "the sender is the bridge's word");
        // receiving off: nobody is heard
        let mut deaf = Settings {
            receive_enabled: false,
            ..sharing()
        };
        deaf.receive(id(2), &place(21), &peers(&friendly, None), now);
        assert!(deaf.session.pings.is_empty());
    }

    #[test]
    fn a_marker_set_is_taken_from_the_worn_group_but_not_from_a_merely_friendly_resident() {
        let friendly = BTreeSet::from([id(2)]);
        let worn = group([4]);
        let now = Instant::now();
        let mut cfg = sharing();
        cfg.receive(id(2), &set_part(), &peers(&friendly, Some(&worn)), now);
        assert!(cfg.session.inbox.senders.is_empty() && !cfg.session.share_error);
        cfg.receive(id(4), &set_part(), &peers(&friendly, Some(&worn)), now);
        cfg.sides.set_stance(&mut cfg.recipients, id(4), Stance::Hostile);
        let before = cfg.session.inbox.clone();
        cfg.receive(id(4), &set_part(), &peers(&friendly, Some(&worn)), now);
        assert_eq!(cfg.session.inbox, before, "hostile by name wins over the group");
        assert_ne!(before, transfer::Inbox::default(), "the member's part was kept");
    }

    #[test]
    fn our_ping_goes_to_the_friendly_residents_and_remembers_them() {
        let friendly = BTreeSet::from([id(1), id(2), id(3)]);
        let now = Instant::now();
        let mut cfg = sharing();
        cfg.sides.hostile.insert(id(3));
        assert!(cfg.ping_at([1.0, 2.0, 3.0], 0, now));
        assert!(cfg.send(&peers(&friendly, None), false, now).is_empty(), "no bridge: it waits");
        let loading = Peers {
            friendly_ready: false,
            ..peers(&friendly, None)
        };
        assert!(cfg.send(&loading, true, now).is_empty(), "the group's list first");
        let packets = cfg.send(&peers(&friendly, None), true, now);
        assert_eq!(packets.len(), 1);
        assert_eq!(packets[0].targets, vec![id(2)], "neither ourselves nor a hostile");
        assert_eq!(cfg.session.pings[0].recipients, BTreeSet::from([id(2)]));
        assert_eq!(cfg.session.pings[0].sharing, ShareState::Attempted);
        assert!(cfg.send(&peers(&friendly, None), true, now).is_empty(), "sent once");
    }

    #[test]
    fn a_ping_with_no_friend_in_the_region_is_ours_alone() {
        let now = Instant::now();
        for friendly in [BTreeSet::new(), BTreeSet::from([id(5000)])] {
            let mut cfg = sharing();
            assert!(cfg.ping_at([1.0, 2.0, 3.0], 0, now));
            assert!(cfg.send(&peers(&friendly, None), true, now).is_empty());
            assert_eq!(cfg.session.pings[0].sharing, ShareState::Local);
            assert!(!cfg.session.share_error, "nothing went wrong");
        }
    }

    #[test]
    fn a_huge_group_reaches_its_members_of_the_region() {
        let now = Instant::now();
        let friendly: BTreeSet<Uuid> = (2..5000).map(id).collect();
        let worn = group(1..5000);
        let here: BTreeSet<Uuid> = [1, 2, 3, 7000].map(id).into();
        let around = Peers {
            here: &here,
            ..peers(&friendly, Some(&worn))
        };
        let mut cfg = sharing();
        cfg.sides.active_group = true;
        assert!(cfg.ping_at([1.0, 2.0, 3.0], 0, now));
        cfg.add_marker([1.0, 2.0, 3.0]);
        cfg.send_markers(false);
        let packets = cfg.send(&around, true, now);
        assert_eq!(packets.len(), 2, "the ping and a part of the set");
        assert!(packets.iter().all(|p| p.targets == [id(2), id(3)]));
        assert_eq!(cfg.session.pings[0].sharing, ShareState::Attempted);
    }

    #[test]
    fn a_set_goes_to_the_worn_group_in_queries_the_bridge_takes() {
        let worn = group(1..=40);
        let friendly = BTreeSet::from([id(99)]);
        let start = Instant::now();
        let mut cfg = sharing();
        cfg.sides.active_group = true;
        cfg.add_marker([1.0, 2.0, 3.0]);
        cfg.send_markers(false);
        let parts = cfg.session.set_outgoing.len();
        assert!(parts > 1);
        assert!(cfg.send(&peers(&friendly, None), true, start).is_empty(), "the member list first");
        let packets = cfg.send(&peers(&friendly, Some(&worn)), true, start);
        let sent: BTreeSet<Uuid> = packets.iter().flat_map(|p| p.targets.iter().copied()).collect();
        assert_eq!(sent, (2..=40).map(id).collect(), "the group but ourselves, and nobody else");
        for packet in &packets {
            assert!(packet.targets.len() <= QUERY_TARGETS);
            assert!(packet.payload.len() + packet.targets.len() * TARGET_CHARS <= QUERY_CHARS);
        }
        assert!(
            cfg.send(&peers(&friendly, Some(&worn)), true, start).is_empty(),
            "one part each period"
        );
        assert!(!cfg.send(&peers(&friendly, Some(&worn)), true, start + SET_PERIOD).is_empty());
        assert_eq!(cfg.session.set_outgoing.len(), parts - 2);
    }

    #[test]
    fn sharing_switched_off_forgets_what_waited() {
        let now = Instant::now();
        let friendly = BTreeSet::from([id(2)]);
        let mut cfg = sharing();
        assert!(cfg.ping_at([1.0, 2.0, 3.0], 0, now));
        cfg.share = false;
        assert!(cfg.send(&peers(&friendly, None), true, now).is_empty());
        assert!(cfg.session.outgoing.is_empty());
        assert_eq!(cfg.session.pings[0].sharing, ShareState::Local);
    }
}
