mod api;
mod theme;

use api::{
    create_pair_ticket, fetch_status, format_bytes, open_folder, pick_files_native,
    read_local_files, revoke_device, share_file, spawn_ws_listener, start_daemon_service,
    unshare_file, LocalFileItem, UiMsg,
};
use eframe::egui::{self, Color32, Margin, RichText, Rounding, Stroke};
use maca_connect_proto::{PairTicket, StatusResponse};
use std::{
    path::PathBuf,
    sync::{
        mpsc::{self, Receiver, Sender},
        Arc,
    },
    thread,
    time::{Duration, Instant},
};
use theme::{build_app_icon, build_qr_matrix, ObsidianTheme};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tab {
    Overview,
    Pair,
    Files,
    Devices,
}

struct MacaConnectApp {
    theme: ObsidianTheme,
    tab: Tab,
    tx: Sender<UiMsg>,
    rx: Receiver<UiMsg>,
    status: Option<StatusResponse>,
    daemon_err: Option<String>,
    ticket: Option<PairTicket>,
    qr_matrix: Option<(usize, Vec<bool>)>,
    shared_files: Vec<LocalFileItem>,
    incoming_files: Vec<LocalFileItem>,
    activity: Vec<String>,
    toast: Option<(String, bool, Instant)>,
    last_poll: Instant,
}

impl MacaConnectApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let theme = ObsidianTheme::load_from_maca_os();
        theme.apply(&cc.egui_ctx);

        let (tx, rx) = mpsc::channel();
        spawn_ws_listener(cc.egui_ctx.clone(), tx.clone());

        let mut app = Self {
            theme,
            tab: Tab::Overview,
            tx,
            rx,
            status: None,
            daemon_err: None,
            ticket: None,
            qr_matrix: None,
            shared_files: Vec::new(),
            incoming_files: Vec::new(),
            activity: vec!["Maca Connect listo en la red Wi-Fi local".to_string()],
            toast: None,
            last_poll: Instant::now(),
        };
        app.request_refresh(&cc.egui_ctx);
        app
    }

    fn push_toast(&mut self, text: impl Into<String>, is_err: bool) {
        self.toast = Some((text.into(), is_err, Instant::now() + Duration::from_secs(3)));
    }

    fn request_refresh(&self, ctx: &egui::Context) {
        let tx = self.tx.clone();
        let ctx = ctx.clone();
        thread::spawn(move || {
            let res = fetch_status();
            let files = res.as_ref().ok().map(|st| read_local_files(&st.incoming_dir));
            let _ = tx.send(UiMsg::Status(res));
            if let Some((shared, incoming)) = files {
                let _ = tx.send(UiMsg::Files { shared, incoming });
            }
            ctx.request_repaint();
        });
    }

    fn request_pair_ticket(&self, ctx: &egui::Context) {
        let tx = self.tx.clone();
        let ctx = ctx.clone();
        thread::spawn(move || {
            let _ = tx.send(UiMsg::PairTicket(create_pair_ticket()));
            ctx.request_repaint();
        });
    }

    fn share_paths(&self, paths: Vec<PathBuf>, ctx: &egui::Context) {
        if paths.is_empty() {
            return;
        }
        let tx = self.tx.clone();
        let ctx = ctx.clone();
        thread::spawn(move || {
            let mut ok_count = 0usize;
            let mut last_err = None;
            for p in paths {
                match share_file(&p) {
                    Ok(_) => ok_count += 1,
                    Err(e) => last_err = Some(e),
                }
            }
            if ok_count > 0 {
                let _ = tx.send(UiMsg::Toast {
                    text: format!("{} archivo(s) listos en tu teléfono", ok_count),
                    is_err: false,
                });
                let _ = tx.send(UiMsg::NeedRefresh);
            } else if let Some(e) = last_err {
                let _ = tx.send(UiMsg::Toast {
                    text: e,
                    is_err: true,
                });
            }
            ctx.request_repaint();
        });
    }

    fn drain_messages(&mut self, ctx: &egui::Context) {
        let mut need_refresh = false;
        while let Ok(msg) = self.rx.try_recv() {
            match msg {
                UiMsg::Status(Ok(st)) => {
                    self.daemon_err = None;
                    self.status = Some(st);
                }
                UiMsg::Status(Err(e)) => {
                    self.daemon_err = Some(e);
                    self.status = None;
                }
                UiMsg::PairTicket(Ok(t)) => {
                    self.qr_matrix = build_qr_matrix(&t.url);
                    self.ticket = Some(t);
                }
                UiMsg::PairTicket(Err(e)) => {
                    self.push_toast(e, true);
                }
                UiMsg::Files { shared, incoming } => {
                    self.shared_files = shared;
                    self.incoming_files = incoming;
                }
                UiMsg::Toast { text, is_err } => {
                    self.push_toast(text, is_err);
                }
                UiMsg::WsActivity(line) => {
                    self.activity.insert(0, line);
                    self.activity.truncate(12);
                }
                UiMsg::NeedRefresh => need_refresh = true,
            }
        }
        if need_refresh {
            self.request_refresh(ctx);
        }
    }

    fn draw_header(&mut self, ctx: &egui::Context) {
        let t = self.theme;
        egui::TopBottomPanel::top("maca_header")
            .frame(
                egui::Frame::none()
                    .fill(t.sidebar)
                    .stroke(Stroke::new(1.0, t.border))
                    .inner_margin(Margin::symmetric(18.0, 12.0)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let (badge_rect, _) =
                        ui.allocate_exact_size(egui::vec2(34.0, 34.0), egui::Sense::hover());
                    ui.painter()
                        .rect_filled(badge_rect, Rounding::same(10.0), t.accent);
                    ui.painter().text(
                        badge_rect.center(),
                        egui::Align2::CENTER_CENTER,
                        "M",
                        egui::FontId::proportional(18.0),
                        Color32::from_rgb(7, 10, 20),
                    );

                    ui.add_space(4.0);
                    ui.vertical(|ui| {
                        ui.label(RichText::new("Maca Connect").size(17.0).strong());
                        let sub = if let Some(st) = &self.status {
                            format!(
                                "v{}  ·  http://{}:{}  ·  mDNS {}",
                                st.version,
                                st.lan_ip,
                                st.port,
                                if st.mdns_active { "activo" } else { "inactivo" }
                            )
                        } else {
                            "Servicio desconectado".to_string()
                        };
                        ui.label(RichText::new(sub).size(11.5).color(t.muted));
                    });

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("Actualizar").clicked() {
                            self.request_refresh(ctx);
                        }
                        ui.add_space(6.0);
                        let (dot_col, txt) = if let Some(st) = &self.status {
                            if st.paired_count > 0 {
                                (t.ok, format!("{} enlazado(s)", st.paired_count))
                            } else {
                                (t.cyan, "Esperando teléfono".to_string())
                            }
                        } else {
                            (t.warn, "Sin servicio".to_string())
                        };
                        egui::Frame::none()
                            .fill(Color32::from_rgba_unmultiplied(
                                dot_col.r(),
                                dot_col.g(),
                                dot_col.b(),
                                32,
                            ))
                            .rounding(Rounding::same(99.0))
                            .stroke(Stroke::new(1.0, dot_col))
                            .inner_margin(Margin::symmetric(12.0, 5.0))
                            .show(ui, |ui| {
                                ui.label(RichText::new(txt).size(11.5).strong().color(dot_col));
                            });
                    });
                });
            });
    }

    fn draw_sidebar(&mut self, ctx: &egui::Context) {
        let t = self.theme;
        egui::SidePanel::left("maca_sidebar")
            .resizable(false)
            .exact_width(196.0)
            .frame(
                egui::Frame::none()
                    .fill(t.sidebar)
                    .stroke(Stroke::new(1.0, t.border))
                    .inner_margin(Margin::symmetric(12.0, 14.0)),
            )
            .show(ctx, |ui| {
                let items = [
                    (Tab::Overview, "Resumen"),
                    (Tab::Pair, "Emparejar QR"),
                    (Tab::Files, "Archivos"),
                    (Tab::Devices, "Dispositivos"),
                ];
                for (tab, label) in items {
                    let active = self.tab == tab;
                    let fill = if active {
                        Color32::from_rgba_unmultiplied(t.accent.r(), t.accent.g(), t.accent.b(), 52)
                    } else {
                        Color32::TRANSPARENT
                    };
                    let stroke = if active {
                        Stroke::new(1.0, t.cyan)
                    } else {
                        Stroke::NONE
                    };
                    let btn = egui::Button::new(
                        RichText::new(label)
                            .size(14.0)
                            .strong()
                            .color(if active { t.text } else { t.muted }),
                    )
                    .min_size(egui::vec2(170.0, 38.0))
                    .fill(fill)
                    .stroke(stroke)
                    .rounding(Rounding::same(12.0));

                    if ui.add(btn).clicked() {
                        self.tab = tab;
                        if tab == Tab::Pair && self.ticket.is_none() {
                            self.request_pair_ticket(ctx);
                        }
                        self.request_refresh(ctx);
                    }
                }

                ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                    if let Some(st) = self.status.clone() {
                        if ui
                            .add(
                                egui::Button::new("Abrir Descargas")
                                    .min_size(egui::vec2(170.0, 34.0)),
                            )
                            .clicked()
                        {
                            open_folder(&st.incoming_dir);
                        }
                    }
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new("Arrastra archivos aquí para enviarlos a tu teléfono.")
                            .size(11.0)
                            .color(t.muted),
                    );
                });
            });
    }

    fn draw_overview(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let t = self.theme;
        if let Some(err) = self.daemon_err.clone() {
            t.card_frame().show(ui, |ui| {
                ui.label(RichText::new("Servicio en segundo plano detenido").size(15.0).strong().color(t.warn));
                ui.label(RichText::new(err).color(t.muted));
                ui.add_space(6.0);
                if ui
                    .add(
                        egui::Button::new(RichText::new("Iniciar maca-connectd").strong().color(Color32::from_rgb(7, 10, 20)))
                            .fill(t.accent),
                    )
                    .clicked()
                {
                    let tx = self.tx.clone();
                    let ctx2 = ctx.clone();
                    thread::spawn(move || {
                        let ok = start_daemon_service();
                        thread::sleep(Duration::from_millis(500));
                        let _ = tx.send(UiMsg::Toast {
                            text: if ok {
                                "Servicio maca-connectd iniciado".to_string()
                            } else {
                                "No se pudo iniciar el servicio".to_string()
                            },
                            is_err: !ok,
                        });
                        let _ = tx.send(UiMsg::NeedRefresh);
                        ctx2.request_repaint();
                    });
                }
            });
            return;
        }

        let Some(st) = self.status.clone() else {
            ui.label(RichText::new("Conectando con maca-connectd...").color(t.muted));
            return;
        };

        ui.columns(3, |cols| {
            cols[0].vertical(|ui| {
                t.card_frame().show(ui, |ui| {
                    ui.label(RichText::new("EQUIPO EN RED").size(10.5).strong().color(t.muted));
                    ui.label(RichText::new(&st.host_name).size(18.0).strong());
                    ui.label(RichText::new(format!("{}:{}", st.lan_ip, st.port)).size(12.0).color(t.cyan));
                });
            });
            cols[1].vertical(|ui| {
                t.card_frame().show(ui, |ui| {
                    ui.label(RichText::new("TELÉFONOS").size(10.5).strong().color(t.muted));
                    ui.label(RichText::new(format!("{}", st.paired_count)).size(18.0).strong().color(t.ok));
                    ui.label(RichText::new("Emparejados por token").size(12.0).color(t.muted));
                });
            });
            cols[2].vertical(|ui| {
                t.card_frame().show(ui, |ui| {
                    ui.label(RichText::new("ARCHIVOS").size(10.5).strong().color(t.muted));
                    ui.label(
                        RichText::new(format!("{} env · {} rec", self.shared_files.len(), self.incoming_files.len()))
                            .size(16.0)
                            .strong(),
                    );
                    ui.label(RichText::new("Descargas/MacaConnect").size(12.0).color(t.muted));
                });
            });
        });

        ui.add_space(6.0);
        t.card_frame().show(ui, |ui| {
            ui.label(RichText::new("ACCIONES RÁPIDAS").size(11.0).strong().color(t.muted));
            ui.horizontal(|ui| {
                if ui
                    .add(
                        egui::Button::new(RichText::new("Mostrar código QR").strong().color(Color32::from_rgb(7, 10, 20)))
                            .fill(t.cyan),
                    )
                    .clicked()
                {
                    self.tab = Tab::Pair;
                    self.request_pair_ticket(ctx);
                }
                if ui.button("Enviar archivo al teléfono").clicked() {
                    let tx = self.tx.clone();
                    let ctx2 = ctx.clone();
                    thread::spawn(move || {
                        let chosen = pick_files_native();
                        let mut ok_count = 0usize;
                        for p in chosen {
                            if share_file(&p).is_ok() {
                                ok_count += 1;
                            }
                        }
                        if ok_count > 0 {
                            let _ = tx.send(UiMsg::Toast {
                                text: format!("{} archivo(s) compartidos con tu teléfono", ok_count),
                                is_err: false,
                            });
                            let _ = tx.send(UiMsg::NeedRefresh);
                            ctx2.request_repaint();
                        }
                    });
                }
                if ui.button("Abrir carpeta recibidos").clicked() {
                    open_folder(&st.incoming_dir);
                }
            });
        });

        ui.add_space(6.0);
        t.card_frame().show(ui, |ui| {
            ui.label(RichText::new("ACTIVIDAD EN VIVO").size(11.0).strong().color(t.muted));
            for item in &self.activity {
                ui.label(RichText::new(format!("•  {}", item)).size(13.0));
            }
        });
    }

    fn draw_pair(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let t = self.theme;
        t.card_frame().show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("EMPAREJAR TELÉFONO POR WI-FI").size(11.0).strong().color(t.muted));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Generar nuevo QR").clicked() {
                        self.request_pair_ticket(ctx);
                    }
                });
            });
            ui.add_space(6.0);

            if let Some(ticket) = self.ticket.clone() {
                ui.horizontal(|ui| {
                    if let Some((w, bits)) = &self.qr_matrix {
                        let pad = 2usize;
                        let total = *w + pad * 2;
                        let box_size = 240.0;
                        let (rect, _) = ui.allocate_exact_size(egui::vec2(box_size, box_size), egui::Sense::hover());
                        ui.painter().rect_filled(rect, Rounding::same(16.0), Color32::WHITE);
                        let cell = box_size / total as f32;
                        let dark = Color32::from_rgb(8, 12, 24);
                        for y in 0..*w {
                            for x in 0..*w {
                                if bits[y * *w + x] {
                                    let r = egui::Rect::from_min_size(
                                        egui::pos2(rect.min.x + (x + pad) as f32 * cell, rect.min.y + (y + pad) as f32 * cell),
                                        egui::vec2(cell + 0.35, cell + 0.35),
                                    );
                                    ui.painter().rect_filled(r, Rounding::ZERO, dark);
                                }
                            }
                        }
                    }

                    ui.add_space(16.0);
                    ui.vertical(|ui| {
                        ui.label(RichText::new("Escanea con tu teléfono").size(18.0).strong());
                        ui.label(
                            RichText::new("Asegúrate de estar en el mismo Wi-Fi. El enlace caduca en 5 minutos y es de un solo uso.")
                                .color(t.muted),
                        );
                        ui.add_space(12.0);
                        ui.label(RichText::new("PIN MANUAL").size(10.5).strong().color(t.muted));
                        ui.label(
                            RichText::new(&ticket.pin)
                                .size(34.0)
                                .strong()
                                .monospace()
                                .color(t.cyan),
                        );
                        ui.add_space(10.0);
                        ui.label(RichText::new("ENLACE DIRECTO").size(10.5).strong().color(t.muted));
                        ui.label(RichText::new(&ticket.url).size(12.0).monospace().color(t.text));
                        ui.add_space(6.0);
                        if ui.button("Copiar enlace").clicked() {
                            ctx.copy_text(ticket.url.clone());
                            self.push_toast("Enlace copiado al portapapeles", false);
                        }
                    });
                });
            } else {
                ui.label(RichText::new("Generando código QR seguro...").color(t.muted));
            }
        });
    }

    fn draw_files(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let t = self.theme;
        t.card_frame().show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(RichText::new("ENVIAR ARCHIVOS AL TELÉFONO").size(11.0).strong().color(t.muted));
                    ui.label(RichText::new("Arrastra archivos a esta ventana o selecciónalos desde tu PC.").color(t.muted));
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .add(
                            egui::Button::new(RichText::new("Elegir archivos").strong().color(Color32::from_rgb(7, 10, 20)))
                                .fill(t.accent),
                        )
                        .clicked()
                    {
                        let tx = self.tx.clone();
                        let ctx2 = ctx.clone();
                        thread::spawn(move || {
                            let chosen = pick_files_native();
                            let mut ok_count = 0usize;
                            for p in chosen {
                                if share_file(&p).is_ok() {
                                    ok_count += 1;
                                }
                            }
                            if ok_count > 0 {
                                let _ = tx.send(UiMsg::Toast {
                                    text: format!("{} archivo(s) compartidos", ok_count),
                                    is_err: false,
                                });
                                let _ = tx.send(UiMsg::NeedRefresh);
                                ctx2.request_repaint();
                            }
                        });
                    }
                });
            });

            ui.add_space(6.0);
            if self.shared_files.is_empty() {
                ui.label(RichText::new("No hay archivos compartidos ahora.").size(12.5).color(t.muted));
            } else {
                for f in self.shared_files.clone() {
                    egui::Frame::none()
                        .fill(t.card_alt)
                        .rounding(Rounding::same(12.0))
                        .inner_margin(Margin::symmetric(12.0, 8.0))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.vertical(|ui| {
                                    ui.label(RichText::new(&f.name).strong());
                                    ui.label(RichText::new(format_bytes(f.size_bytes)).size(11.0).color(t.muted));
                                });
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    if ui
                                        .add(egui::Button::new(RichText::new("Quitar").color(t.danger)))
                                        .clicked()
                                    {
                                        let name = f.name.clone();
                                        let tx = self.tx.clone();
                                        let ctx2 = ctx.clone();
                                        thread::spawn(move || {
                                            match unshare_file(&name) {
                                                Ok(_) => {
                                                    let _ = tx.send(UiMsg::Toast {
                                                        text: format!("Quitado: {}", name),
                                                        is_err: false,
                                                    });
                                                    let _ = tx.send(UiMsg::NeedRefresh);
                                                }
                                                Err(e) => {
                                                    let _ = tx.send(UiMsg::Toast { text: e, is_err: true });
                                                }
                                            }
                                            ctx2.request_repaint();
                                        });
                                    }
                                });
                            });
                        });
                }
            }
        });

        ui.add_space(6.0);
        t.card_frame().show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("RECIBIDOS DESDE EL TELÉFONO").size(11.0).strong().color(t.muted));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if let Some(st) = &self.status {
                        if ui.button("Abrir carpeta").clicked() {
                            open_folder(&st.incoming_dir);
                        }
                    }
                });
            });
            if self.incoming_files.is_empty() {
                ui.label(RichText::new("Aún no has recibido archivos en Descargas/MacaConnect.").size(12.5).color(t.muted));
            } else {
                for f in &self.incoming_files {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(&f.name).size(13.0));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(RichText::new(format_bytes(f.size_bytes)).size(11.5).color(t.muted));
                        });
                    });
                }
            }
        });
    }

    fn draw_devices(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let t = self.theme;
        t.card_frame().show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("DISPOSITIVOS ENLAZADOS").size(11.0).strong().color(t.muted));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("+ Enlazar otro").clicked() {
                        self.tab = Tab::Pair;
                        self.request_pair_ticket(ctx);
                    }
                });
            });
            ui.add_space(6.0);
            let devices = self
                .status
                .as_ref()
                .map(|s| s.devices.clone())
                .unwrap_or_default();
            if devices.is_empty() {
                ui.label(RichText::new("No hay teléfonos enlazados todavía.").color(t.muted));
            } else {
                for d in devices {
                    egui::Frame::none()
                        .fill(t.card_alt)
                        .rounding(Rounding::same(14.0))
                        .inner_margin(Margin::symmetric(14.0, 10.0))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.vertical(|ui| {
                                    ui.label(RichText::new(&d.name).size(14.5).strong());
                                    ui.label(RichText::new(format!("ID: {}", d.id)).size(11.5).monospace().color(t.muted));
                                });
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    if ui
                                        .add(egui::Button::new(RichText::new("Desvincular").color(t.danger)))
                                        .clicked()
                                    {
                                        let id = d.id.clone();
                                        let tx = self.tx.clone();
                                        let ctx2 = ctx.clone();
                                        thread::spawn(move || {
                                            match revoke_device(&id) {
                                                Ok(_) => {
                                                    let _ = tx.send(UiMsg::Toast {
                                                        text: "Dispositivo desvinculado".to_string(),
                                                        is_err: false,
                                                    });
                                                    let _ = tx.send(UiMsg::NeedRefresh);
                                                }
                                                Err(e) => {
                                                    let _ = tx.send(UiMsg::Toast { text: e, is_err: true });
                                                }
                                            }
                                            ctx2.request_repaint();
                                        });
                                    }
                                });
                            });
                        });
                }
            }
        });
    }
}

impl eframe::App for MacaConnectApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.drain_messages(ctx);

        if self.last_poll.elapsed() > Duration::from_secs(12) {
            self.last_poll = Instant::now();
            self.request_refresh(ctx);
        }

        // Captura archivos arrastrados sobre la ventana
        let dropped: Vec<PathBuf> = ctx.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .filter_map(|f| f.path.clone())
                .collect()
        });
        if !dropped.is_empty() {
            self.share_paths(dropped, ctx);
        }

        self.draw_header(ctx);
        self.draw_sidebar(ctx);

        let t = self.theme;
        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(t.bg).inner_margin(Margin::same(18.0)))
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| match self.tab {
                    Tab::Overview => self.draw_overview(ui, ctx),
                    Tab::Pair => self.draw_pair(ui, ctx),
                    Tab::Files => self.draw_files(ui, ctx),
                    Tab::Devices => self.draw_devices(ui, ctx),
                });
            });

        // Overlay visual al arrastrar archivos sobre la ventana
        if ctx.input(|i| !i.raw.hovered_files.is_empty()) {
            let rect = ctx.screen_rect();
            let painter = ctx.layer_painter(egui::LayerId::new(
                egui::Order::Foreground,
                egui::Id::new("drop_overlay"),
            ));
            painter.rect_filled(rect, Rounding::ZERO, Color32::from_rgba_unmultiplied(6, 10, 22, 210));
            painter.rect_stroke(
                rect.shrink(18.0),
                Rounding::same(22.0),
                Stroke::new(2.5, t.cyan),
            );
            painter.text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                "Suelta los archivos para enviarlos a tu teléfono",
                egui::FontId::proportional(22.0),
                t.cyan,
            );
        }

        // Toast inferior
        if let Some((text, is_err, until)) = &self.toast {
            if Instant::now() < *until {
                let rect = ctx.screen_rect();
                let painter = ctx.layer_painter(egui::LayerId::new(
                    egui::Order::Foreground,
                    egui::Id::new("toast_layer"),
                ));
                let col = if *is_err { t.danger } else { t.cyan };
                let box_rect = egui::Rect::from_center_size(
                    egui::pos2(rect.center().x, rect.max.y - 34.0),
                    egui::vec2(380.0, 38.0),
                );
                painter.rect_filled(box_rect, Rounding::same(99.0), Color32::from_rgb(16, 23, 44));
                painter.rect_stroke(box_rect, Rounding::same(99.0), Stroke::new(1.2, col));
                painter.text(
                    box_rect.center(),
                    egui::Align2::CENTER_CENTER,
                    text,
                    egui::FontId::proportional(13.0),
                    t.text,
                );
                ctx.request_repaint_after(Duration::from_millis(250));
            } else {
                self.toast = None;
            }
        }
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([920.0, 600.0])
            .with_min_inner_size([720.0, 480.0])
            .with_title("Maca Connect")
            .with_app_id("maca-connect")
            .with_icon(Arc::new(build_app_icon())),
        ..Default::default()
    };
    eframe::run_native(
        "Maca Connect",
        options,
        Box::new(|cc| Ok(Box::new(MacaConnectApp::new(cc)))),
    )
}
