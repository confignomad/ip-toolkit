//! IP Toolkit: the window. The math is in logic.rs and the text in report.rs.
//!
//! egui is an "immediate mode" GUI: `App::ui` below runs again for every
//! frame and describes the whole window from the values in `App`. There are
//! no widget objects to keep in step, which is why this file is short.

// Release builds on Windows: no console window behind the app.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod logic;
mod report;

use eframe::egui;
use egui::text::{CCursor, CCursorRange};
use logic::RandomKind;

const TITLE: &str = "IP Toolkit";
const BLUE: egui::Color32 = egui::Color32::from_rgb(31, 83, 141);
/// Width of the labels in front of the input fields.
const LABEL_WIDTH: f32 = 130.0;

fn main() -> eframe::Result {
    // The window and taskbar icon: a simpler drawing that stays clear at
    // small sizes. `include_bytes!` builds the file into the program.
    let icon = eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon-window.png"))
        .expect("assets/icon-window.png is a valid PNG");
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            // Wide enough for 74 columns of output, the widest any tool makes.
            .with_inner_size([700.0, 760.0])
            .with_min_inner_size([480.0, 400.0])
            .with_icon(icon),
        ..Default::default()
    };
    eframe::run_native(TITLE, options, Box::new(|cc| Ok(Box::new(App::new(&cc.egui_ctx)))))
}

/// The tools, in menu order (alphabetical).
#[derive(Clone, Copy, PartialEq)]
enum Tool {
    BgpAsn,
    EmbedIpv4,
    Ipv4Calculator,
    Ipv4Hex,
    Ipv4InIpv6,
    Ipv6Calculator,
    OspfArea,
    PrefixConverter,
    RandomAddress,
}

impl Tool {
    const ALL: [Tool; 9] = [
        Tool::BgpAsn,
        Tool::EmbedIpv4,
        Tool::Ipv4Calculator,
        Tool::Ipv4Hex,
        Tool::Ipv4InIpv6,
        Tool::Ipv6Calculator,
        Tool::OspfArea,
        Tool::PrefixConverter,
        Tool::RandomAddress,
    ];

    fn name(self) -> &'static str {
        match self {
            Tool::BgpAsn => "BGP ASN Converter",
            Tool::EmbedIpv4 => "Embed IPv4 in Prefix",
            Tool::Ipv4Calculator => "IPv4 Calculator",
            Tool::Ipv4Hex => "IPv4 → Hex",
            Tool::Ipv4InIpv6 => "IPv4-in-IPv6 Embeddings",
            Tool::Ipv6Calculator => "IPv6 Calculator",
            Tool::OspfArea => "OSPF Area Converter",
            Tool::PrefixConverter => "Prefix Converter",
            Tool::RandomAddress => "Random Address Generator",
        }
    }

    /// The text on the button that runs the tool.
    fn action(self) -> &'static str {
        match self {
            Tool::Ipv4Calculator | Tool::Ipv6Calculator => "Calculate",
            Tool::EmbedIpv4 => "Embed",
            Tool::RandomAddress => "Generate",
            _ => "Convert",
        }
    }

    /// The input fields: (label, grey example text). One or two per tool.
    fn fields(self) -> &'static [(&'static str, &'static str)] {
        match self {
            Tool::BgpAsn => &[("AS Number:", "65550  or  1.14")],
            Tool::EmbedIpv4 => {
                &[("IPv6 Prefix:", "fd2b:1a9c:7e3f::/48"), ("IPv4 Address:", "172.31.16.1")]
            }
            Tool::Ipv4Calculator => &[("Address / Prefix:", "192.168.1.0/24")],
            Tool::Ipv4Hex | Tool::Ipv4InIpv6 => &[("IPv4 Address:", "192.168.1.1")],
            Tool::Ipv6Calculator => &[("Address / Prefix:", "2001:db8::/32")],
            Tool::OspfArea => &[("OSPF Area:", "10  or  0.0.0.10")],
            Tool::PrefixConverter => &[("Value:", "64  or  2001:db8::1")],
            Tool::RandomAddress => &[
                ("Prefix (optional):", "blank = 2000::/4; e.g. 2001:db8::/64"),
                ("How many (1-100):", "1"),
            ],
        }
    }
}

/// Everything the window remembers between frames.
struct App {
    tool: Tool,
    /// What's typed in each tool's fields, so switching tools keeps it.
    inputs: [[String; 2]; Tool::ALL.len()],
    random_kind: RandomKind,
    /// Prefix Converter: false = prefix length, true = address form.
    address_mode: bool,
    output: String,
    /// Put the cursor in the first field as soon as possible.
    focus_first: bool,
    /// The selection to keep while a field's right-click menu is open.
    menu_selection: Option<CCursorRange>,
}

impl App {
    fn new(ctx: &egui::Context) -> Self {
        ctx.set_theme(egui::Theme::Dark);
        // The normal text font has no "≡" or "→". The built-in code font
        // does, so use it for any character the normal one is missing.
        let mut fonts = egui::FontDefinitions::default();
        fonts.families.entry(egui::FontFamily::Proportional).or_default().push("Hack".into());
        ctx.set_fonts(fonts);
        ctx.all_styles_mut(|style| {
            style.spacing.item_spacing = egui::vec2(8.0, 8.0);
            style.spacing.button_padding = egui::vec2(10.0, 5.0);
            style.spacing.interact_size.y = 28.0;
            // The default grey is hard to read on the dark background.
            style.visuals.override_text_color = Some(egui::Color32::from_gray(220));
        });
        App {
            tool: Tool::Ipv6Calculator,
            inputs: Default::default(),
            random_kind: RandomKind::HostInPrefix,
            address_mode: false,
            output: String::new(),
            focus_first: true,
            menu_selection: None,
        }
    }

    fn select(&mut self, tool: Tool) {
        self.tool = tool;
        self.output.clear();
        self.focus_first = true;
    }

    /// Run the current tool. An error message goes in the same box.
    fn run(&mut self) {
        let [a, b] = &self.inputs[self.tool as usize];
        let result = match self.tool {
            Tool::BgpAsn => report::asn(a),
            Tool::EmbedIpv4 => report::embed(a, b),
            Tool::Ipv4Calculator => report::ipv4(a),
            Tool::Ipv4Hex => report::ipv4_hex(a),
            Tool::Ipv4InIpv6 => report::embeddings(a),
            Tool::Ipv6Calculator => report::ipv6(a),
            Tool::OspfArea => report::ospf_area(a),
            Tool::PrefixConverter if self.address_mode => report::address_form(a),
            Tool::PrefixConverter => report::prefix_length(a),
            Tool::RandomAddress => report::random(self.random_kind, a, b),
        };
        self.output = result.unwrap_or_else(|message| message);
    }

    fn menu_bar(&mut self, ui: &mut egui::Ui) {
        egui::MenuBar::new().ui(ui, |ui| {
            ui.menu_button("≡", |ui| {
                for (label, page) in [
                    ("About", report::about as fn() -> String),
                    ("Rust Libraries", report::libraries),
                    ("GitHub", report::github),
                    ("RFC References", report::rfcs),
                ] {
                    if ui.button(label).clicked() {
                        self.output = page();
                    }
                }
                ui.separator();
                if ui.button("Exit").clicked() {
                    ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                }
            });
            ui.menu_button("Tools", |ui| {
                for tool in Tool::ALL {
                    if ui.selectable_label(tool == self.tool, tool.name()).clicked() {
                        self.select(tool);
                    }
                }
            });
        });
    }

    /// The input fields and buttons for the current tool.
    fn input_panel(&mut self, ui: &mut egui::Ui) {
        match self.tool {
            Tool::PrefixConverter => {
                const MODES: [&str; 2] =
                    ["Prefix length → count & mask", "Address form (compressed/exploded)"];
                choice(ui, "Mode:", MODES[self.address_mode as usize], |ui| {
                    ui.selectable_value(&mut self.address_mode, false, MODES[0]);
                    ui.selectable_value(&mut self.address_mode, true, MODES[1]);
                });
            }
            Tool::RandomAddress => choice(ui, "Type:", self.random_kind.label(), |ui| {
                for kind in RandomKind::ALL {
                    ui.selectable_value(&mut self.random_kind, kind, kind.label());
                }
            }),
            _ => {}
        }

        // Clicking a tool in the menu takes the keyboard away from the fields
        // in that same frame, so wait for the next one to put the cursor in.
        let mut focus = false;
        if self.focus_first {
            if ui.input(|i| i.pointer.any_released()) {
                ui.ctx().request_repaint();
            } else {
                self.focus_first = false;
                focus = true;
            }
        }

        let mut run = false;
        let texts = &mut self.inputs[self.tool as usize];
        for (i, (field, text)) in self.tool.fields().iter().zip(texts).enumerate() {
            let id = egui::Id::unique(("field", self.tool as usize, i));
            if i == 0 && focus {
                ui.memory_mut(|m| m.request_focus(id));
            }
            run |= text_field(ui, id, *field, text, &mut self.menu_selection);
        }

        ui.horizontal(|ui| {
            let size = [120.0, 30.0];
            let action = egui::RichText::new(self.tool.action()).color(egui::Color32::WHITE);
            run |= ui.add_sized(size, egui::Button::new(action).fill(BLUE)).clicked();
            if ui.add_sized(size, egui::Button::new("Clear")).clicked() {
                self.output.clear();
            }
        });
        if run {
            self.run();
        }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::Panel::top("menu").show(ui, |ui| self.menu_bar(ui));

        egui::CentralPanel::default().show(ui, |ui| {
            ui.vertical_centered(|ui| {
                ui.label(egui::RichText::new(TITLE).size(22.0).strong());
                ui.label(egui::RichText::new(self.tool.name()).size(15.0).weak());
            });
            egui::Frame::group(ui.style()).inner_margin(10.0).show(ui, |ui| self.input_panel(ui));

            // Read-only: a &str can't be edited, but can be selected and copied.
            egui::Frame::new().fill(egui::Color32::from_gray(38)).corner_radius(4.0).show(ui, |ui| {
                egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                    ui.add(
                        egui::TextEdit::multiline(&mut self.output.as_str())
                            .font(egui::FontId::monospace(14.0))
                            .frame(egui::Frame::new().inner_margin(10.0))
                            .desired_width(f32::INFINITY),
                    );
                });
            });
        });
    }
}

/// A label with a fixed width, so the fields line up.
fn row_label(ui: &mut egui::Ui, text: &str) {
    let size = egui::vec2(LABEL_WIDTH, ui.spacing().interact_size.y);
    let layout = egui::Layout::left_to_right(egui::Align::Center);
    ui.allocate_ui_with_layout(size, layout, |ui| {
        ui.set_min_width(LABEL_WIDTH);
        ui.label(text);
    });
}

/// A label and a drop-down list.
fn choice(ui: &mut egui::Ui, label: &str, selected: &str, items: impl FnOnce(&mut egui::Ui)) {
    ui.horizontal(|ui| {
        row_label(ui, label);
        egui::ComboBox::from_id_salt(label).width(280.0).selected_text(selected).show_ui(ui, items);
    });
}

/// A label and a text field with a right-click menu. Returns true when
/// Enter was pressed in it.
fn text_field(
    ui: &mut egui::Ui,
    id: egui::Id,
    (label, hint): (&str, &str),
    text: &mut String,
    menu_selection: &mut Option<CCursorRange>,
) -> bool {
    // Select this range of the field's text.
    let set_selection = |ui: &egui::Ui, range: Option<CCursorRange>| {
        let mut state = egui::TextEdit::load_state(ui.ctx(), id).unwrap_or_default();
        state.cursor.set_char_range(range);
        state.store(ui.ctx(), id);
    };

    ui.horizontal(|ui| {
        row_label(ui, label);
        let before = egui::TextEdit::load_state(ui.ctx(), id).and_then(|s| s.cursor.char_range());
        let response = ui.add(
            egui::TextEdit::singleline(text)
                .id(id)
                .hint_text(hint)
                .margin(egui::vec2(8.0, 6.0))
                .desired_width(f32::INFINITY),
        );

        // A right-click also moves the cursor and drops the selection, which
        // would leave Cut and Copy nothing to work on. So remember it, and
        // put it back until the button is released.
        let (pressed, down) =
            ui.input(|i| (i.pointer.secondary_pressed(), i.pointer.secondary_down()));
        if pressed && response.contains_pointer() {
            *menu_selection = before;
        }
        if down && response.contains_pointer() {
            set_selection(ui, *menu_selection);
        }
        response.context_menu(|ui| {
            let selected = menu_selection.is_some_and(|r| !r.is_empty());
            for (name, enabled, command) in [
                ("Cut", selected, egui::ViewportCommand::RequestCut),
                ("Copy", selected, egui::ViewportCommand::RequestCopy),
                ("Paste", true, egui::ViewportCommand::RequestPaste),
            ] {
                if ui.add_enabled(enabled, egui::Button::new(name)).clicked() {
                    set_selection(ui, *menu_selection);
                    response.request_focus();
                    // The same path as Ctrl+X / C / V.
                    ui.ctx().send_viewport_cmd(command);
                }
            }
            ui.separator();
            if ui.button("Select All").clicked() {
                let end = CCursor::new(text.chars().count());
                set_selection(ui, Some(CCursorRange::two(CCursor::new(0), end)));
                response.request_focus();
            }
        });

        let entered = response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        if entered {
            // Enter normally leaves the field; stay, ready for the next value.
            response.request_focus();
        }
        entered
    })
    .inner
}
