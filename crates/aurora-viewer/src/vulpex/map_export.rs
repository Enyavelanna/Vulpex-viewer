//! The annotated map as a PNG (the region editor's Set tab): the terrain,
//! the markers drawn over it, a title, a legend of the pins, the scale and
//! the north. What the picture needs is copied when the button is pressed;
//! a worker then asks where to save it, makes it and writes it, so the
//! frame loop never waits and a cancel costs no drawing. One picture at a
//! time: the editor's button is off while one is being made.
use super::*;
use crate::combat::export::{self, Sheet};
use aurora_i18n::tr;

impl App {
    pub(super) fn export_marker_map(&mut self, job: ui::combat_editor::ExportJob) {
        if self.vulpex.map_export.is_some() {
            return;
        }
        let Some(region) = self.world.main() else {
            self.world.system_message(tr!("tactical-set-region-required"));
            return;
        };
        let side_m = f64::from(region.heightmap.size_x.max(region.heightmap.size_y));
        let (ox, oy) = aurora_net::handle_to_origin(region.handle);
        let region_name = region.name.clone();
        let view = self.settings.maps.tactical.map_view;
        let Some(inputs) = ui::minimap::export_inputs(&self.world, view, job.transparent, &self.settings.maps) else {
            self.world.system_message(tr!("combat-editor-file-failed"));
            return;
        };
        let cfg = &self.settings.maps.tactical;
        let set = cfg.active_set_name();
        let heading = tr!("combat-export-legend");
        let sheet = Sheet {
            region: &region_name,
            set: &set,
            origin: [f64::from(ox), f64::from(oy)],
            size_m: side_m,
            side: job.side,
            title: job.title,
            legend: job.legend,
            legend_heading: heading,
        };
        let svg = export::svg(&cfg.draw_order(), &sheet);
        let stem = export::file_stem(format!("{region_name} {set}").trim());
        let fonts = ui::fonts::export_faces();
        let ctx = self.egui_ctx.clone();
        let (tx, rx) = std::sync::mpsc::channel();
        let spawned = std::thread::Builder::new().name("vulpex-map-export".into()).spawn(move || {
            let path = rfd::FileDialog::new()
                .set_title(tr!("combat-editor-export-image"))
                .set_file_name(format!("{stem}.png"))
                .add_filter("PNG", &["png"])
                .save_file();
            let _ = tx.send(path.map(|path| {
                let started = Instant::now();
                let base = ui::minimap::export_rasters(&inputs, job.side as usize);
                let written = export::render(&base, &svg, &fonts, job.side, job.transparent)
                    .and_then(|png| crate::atomic_file::write(&path, &png).map_err(|e| e.to_string()));
                match written {
                    Ok(()) => {
                        log::info!("map export: {} px saved in {} ms", job.side, started.elapsed().as_millis());
                        tr!("combat-editor-file-saved", name = path.display().to_string()).to_owned()
                    }
                    Err(e) => {
                        log::warn!("map export: {} px failed: {e}", job.side);
                        tr!("combat-editor-file-failed").to_owned()
                    }
                }
            }));
            ctx.request_repaint();
        });
        match spawned {
            Ok(_) => self.vulpex.map_export = Some(rx),
            Err(e) => {
                log::warn!("map export: cannot start the worker: {e}");
                self.world.system_message(tr!("combat-editor-file-failed"));
            }
        }
    }

    /// The worker's word, once the picture is written (or not).
    pub(super) fn poll_map_export(&mut self) {
        let Some(rx) = &self.vulpex.map_export else {
            return;
        };
        match rx.try_recv() {
            Ok(said) => {
                self.vulpex.map_export = None;
                if let Some(text) = said {
                    self.world.system_message(text);
                }
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => {}
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                self.vulpex.map_export = None;
                self.world.system_message(tr!("combat-editor-file-failed"));
            }
        }
    }
}
