use eframe::egui;

fn configure_korean_font(context: &egui::Context) {
    let font_paths = [
        r"C:\Windows\Fonts\malgun.ttf",
        r"C:\Windows\Fonts\NotoSansKR-Regular.ttf",
        "/System/Library/Fonts/AppleSDGothicNeo.ttc",
        "/usr/share/fonts/truetype/nanum/NanumGothic.ttf",
    ];

    let Some(font_path) = font_paths
        .iter()
        .find_map(|path| std::fs::read(path).ok().map(|bytes| (path, bytes)))
    else {
        eprintln!("한글 폰트를 찾지 못했습니다.");
        return;
    };

    let mut fonts = egui::FontDefinitions::default();
    fonts.font_data.insert(
        "korean".to_owned(),
        egui::FontData::from_owned(font_path.1),
    );

    for family in [
        egui::FontFamily::Proportional,
        egui::FontFamily::Monospace,
    ] {
        fonts
            .families
            .entry(family)
            .or_default()
            .insert(0, "korean".to_owned());
    }

    context.set_fonts(fonts);
    println!("한글 폰트 적용: {}", font_path.0);
}

#[derive(Default)]
struct GuiGraphicsApp {
    count: i32,
    radius: f32,
    red: u8,
    green: u8,
    blue: u8,
}

impl eframe::App for GuiGraphicsApp {
    fn update(&mut self, context: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(context, |ui| {
            ui.heading("Rust GUI 및 그래픽 예제");
            ui.label("egui로 만든 버튼, 슬라이더, 색상 조절 및 그래픽 화면입니다.");

            ui.horizontal(|ui| {
                if ui.button("-").clicked() {
                    self.count -= 1;
                }
                ui.label(format!("카운트: {}", self.count));
                if ui.button("+").clicked() {
                    self.count += 1;
                }
            });

            ui.add(egui::Slider::new(&mut self.radius, 20.0..=120.0).text("원 반지름"));
            ui.add(egui::Slider::new(&mut self.red, 0..=255).text("빨강"));
            ui.add(egui::Slider::new(&mut self.green, 0..=255).text("초록"));
            ui.add(egui::Slider::new(&mut self.blue, 0..=255).text("파랑"));

            let available_width = ui.available_width();
            let (response, painter) =
                ui.allocate_painter(egui::vec2(available_width, 260.0), egui::Sense::hover());
            let canvas = response.rect;

            painter.rect_filled(
                canvas,
                8.0,
                egui::Color32::from_rgb(18, 24, 38),
            );

            let center = canvas.center();
            let circle_color =
                egui::Color32::from_rgb(self.red, self.green, self.blue);
            painter.circle_filled(center, self.radius, circle_color);

            let angle_step = std::f32::consts::TAU / 12.0;
            let orbit_radius = self.radius + 35.0;
            for index in 0..12 {
                let angle = angle_step * index as f32 + self.count as f32 * 0.05;
                let point = center
                    + egui::vec2(angle.cos(), angle.sin()) * orbit_radius;
                painter.circle_filled(
                    point,
                    7.0,
                    egui::Color32::from_rgb(
                        (255 - self.red).min(255),
                        (255 - self.green).min(255),
                        (255 - self.blue).min(255),
                    ),
                );
            }

            painter.text(
                canvas.left_top() + egui::vec2(12.0, 12.0),
                egui::Align2::LEFT_TOP,
                "Custom 2D graphics",
                egui::FontId::proportional(16.0),
                egui::Color32::WHITE,
            );
        });
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Rust GUI 그래픽 예제")
            .with_inner_size(egui::vec2(720.0, 520.0)),
        ..Default::default()
    };

    eframe::run_native(
        "Rust GUI 그래픽 예제",
        options,
        Box::new(|creation_context| {
            configure_korean_font(&creation_context.egui_ctx);
            Ok(Box::<GuiGraphicsApp>::default())
        }),
    )
}
