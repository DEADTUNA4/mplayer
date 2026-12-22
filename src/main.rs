mod deezer;

use deezer::{search_tracks, Track};
use eframe::egui;

struct MPlayer {
    query: String,
    tracks: Vec<Track>,
    status: String,
}

impl Default for MPlayer {
    fn default() -> Self {
        Self {
            query: String::new(),
            tracks: Vec::new(),
            status: "Search Deezer's catalog to get started.".to_owned(),
        }
    }
}

impl eframe::App for MPlayer {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("header").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("MPLAYER");
                ui.label("Music discovery");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label("DEEZER CATALOG");
                });
            });
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.add_space(24.0);
            ui.heading("Find your next track");
            ui.label("Search tracks, then open the official Deezer page to listen.");
            ui.add_space(12.0);

            ui.horizontal(|ui| {
                let search = ui.add(
                    egui::TextEdit::singleline(&mut self.query)
                        .hint_text("Song, artist or album...")
                        .desired_width(420.0),
                );
                let pressed_enter = search.lost_focus()
                    && ui.input(|i| i.key_pressed(egui::Key::Enter));
                if ui.button("Search").clicked() || pressed_enter {
                    match search_tracks(&self.query) {
                        Ok(results) => {
                            self.tracks = results;
                            self.status = format!("Found {} tracks.", self.tracks.len());
                        }
                        Err(error) => self.status = error,
                    }
                }
            });

            ui.add_space(10.0);
            ui.label(&self.status);
            ui.separator();

            egui::ScrollArea::vertical().show(ui, |ui| {
                for track in &self.tracks {
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.strong(&track.title);
                            ui.label(format!("{} · {}", track.artist.name, track.album.title));
                        });
                        ui.with_layout(
                            egui::Layout::right_to_left(egui::Align::Center),
                            |ui| {
                                let minutes = track.duration / 60;
                                let seconds = track.duration % 60;
                                ui.label(format!("{minutes}:{seconds:02}"));
                                if ui.button("Open in Deezer ↗").clicked() {
                                    if let Err(error) = webbrowser::open(&track.link) {
                                        self.status = format!("Could not open browser: {error}");
                                    }
                                }
                            },
                        );
                    });
                    ui.separator();
                }
            });

            ui.add_space(8.0);
            ui.small("MVP: Deezer search and official track links. Full playback requires an authorized player integration.");
            ui.small("Deezer has announced changes to public developer access for January 2027.");
        });
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([900.0, 650.0])
            .with_min_inner_size([640.0, 480.0]),
        ..Default::default()
    };

    eframe::run_native(
        "MPlayer",
        options,
        Box::new(|_cc| Ok(Box::<MPlayer>::default())),
    )
}
