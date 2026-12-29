use eframe::egui::{self, Vec2};
use eframe::glow::{self, HasContext};
use std::sync::Arc;

const VERTEX_SOURCE: &str = include_str!("shaders/glass.vert");
const FRAGMENT_SOURCE: &str = include_str!("shaders/glass.frag");

const GLASS_TRAVEL: f32 = 2.5;
const TEXT_TRAVEL: f32 = 4.0;
const REACH: f32 = 32.0;
const SPRING_RATE: f32 = 32.0;
const PADDING: f32 = 10.0 + GLASS_TRAVEL;

#[derive(Default)]
pub struct MagneticGlass {
    pull: Vec2,
    velocity: Vec2,
}

impl MagneticGlass {
    fn target(rest: egui::Rect, pointer: Option<egui::Pos2>) -> Vec2 {
        let Some(pos) = pointer else {
            return Vec2::ZERO;
        };
        let delta = pos - rest.center();
        let half = rest.size() * 0.5;
        let outside = egui::vec2(
            (delta.x.abs() - half.x).max(0.0),
            (delta.y.abs() - half.y).max(0.0),
        );
        let t = (outside.length() / REACH).clamp(0.0, 1.0);
        let weight = 1.0 - t * t * (3.0 - 2.0 * t);
        let radius = half.x.min(half.y).max(1.0);
        delta * (weight / delta.length().max(radius))
    }

    fn step(&mut self, target: Vec2, dt: f32) -> bool {
        let dt = dt.clamp(0.0, 0.05);
        let offset = self.pull - target;
        let v = self.velocity + offset * SPRING_RATE;
        let decay = (-SPRING_RATE * dt).exp();
        self.pull = target + (offset + v * dt) * decay;
        self.velocity = (self.velocity - v * (SPRING_RATE * dt)) * decay;

        if (self.pull - target).length() < 0.001 && self.velocity.length() < 0.025 {
            self.pull = target;
            self.velocity = Vec2::ZERO;
            return false;
        }
        true
    }

    pub fn button(
        &mut self,
        ui: &mut egui::Ui,
        renderer: &Arc<GlassRenderer>,
        rect: egui::Rect,
        label: &str,
        selected: bool,
    ) -> egui::Response {
        use super::theme::{RADIUS, palette};
        let colors = palette(ui);
        let response = ui
            .interact(rect, ui.scope_id().with(label), egui::Sense::click())
            .on_hover_cursor(egui::CursorIcon::PointingHand);
        let (pointer, dt) =
            ui.input(|i| (i.pointer.hover_pos().filter(|_| i.focused), i.stable_dt));
        if self.step(Self::target(rect, pointer), dt) {
            ui.ctx().request_repaint();
        }
        let shift = self.pull * GLASS_TRAVEL;
        let face = rect.translate(shift);
        let hot = response.hovered() || response.has_focus();
        if hot || selected {
            ui.painter().rect_filled(
                face,
                RADIUS,
                colors
                    .accent
                    .gamma_multiply(if selected { 1.0 } else { 0.09 }),
            );
        }
        paint_glass(ui, rect, renderer, shift);
        let center = rect.center() + self.pull * TEXT_TRAVEL;
        let color = if selected {
            if ui.visuals().dark_mode {
                egui::Color32::BLACK
            } else {
                egui::Color32::WHITE
            }
        } else if hot {
            colors.accent
        } else {
            colors.text
        };
        if label == "Pause" {
            for x in [-3., 3.] {
                ui.painter().line_segment(
                    [center + egui::vec2(x, -5.), center + egui::vec2(x, 5.)],
                    (1.6, color),
                );
            }
        } else if label == "Resume" {
            ui.painter().add(egui::Shape::convex_polygon(
                vec![
                    center + egui::vec2(-4., -6.),
                    center + egui::vec2(6., 0.),
                    center + egui::vec2(-4., 6.),
                ],
                color,
                egui::Stroke::NONE,
            ));
        } else {
            ui.painter().text(
                center,
                egui::Align2::CENTER_CENTER,
                label,
                egui::FontId::proportional(13.),
                color,
            );
        }
        response
    }
}

pub struct GlassRenderer {
    program: glow::Program,
    vao: glow::VertexArray,
}

impl GlassRenderer {
    pub fn new(gl: &glow::Context) -> Result<Self, String> {
        unsafe {
            let vertex = compile_shader(gl, glow::VERTEX_SHADER, VERTEX_SOURCE)?;

            let fragment = compile_shader(gl, glow::FRAGMENT_SHADER, FRAGMENT_SOURCE)?;

            let program = gl.create_program()?;

            gl.attach_shader(program, vertex);
            gl.attach_shader(program, fragment);
            gl.link_program(program);

            gl.delete_shader(vertex);
            gl.delete_shader(fragment);

            if !gl.get_program_link_status(program) {
                let error = gl.get_program_info_log(program);
                gl.delete_program(program);
                return Err(error);
            }

            let vao = gl.create_vertex_array()?;

            Ok(Self { program, vao })
        }
    }
    fn paint(&self, gl: &glow::Context, size: Vec2, offset: Vec2) {
        unsafe {
            gl.use_program(Some(self.program));

            let location = gl.get_uniform_location(self.program, "u_size");
            gl.uniform_2_f32(location.as_ref(), size.x, size.y);

            let radius = gl.get_uniform_location(self.program, "u_radius");
            gl.uniform_1_f32(radius.as_ref(), super::theme::RADIUS as f32);
            let padding = gl.get_uniform_location(self.program, "u_padding");
            gl.uniform_1_f32(padding.as_ref(), PADDING);
            let shift = gl.get_uniform_location(self.program, "u_offset");
            gl.uniform_2_f32(shift.as_ref(), offset.x, offset.y);

            gl.bind_vertex_array(Some(self.vao));

            gl.draw_arrays(glow::TRIANGLE_STRIP, 0, 4);

            gl.bind_vertex_array(None);
            gl.use_program(None);
        }
    }
}

fn paint_glass(ui: &egui::Ui, rect: egui::Rect, renderer: &Arc<GlassRenderer>, offset: Vec2) {
    let renderer = Arc::clone(renderer);
    let rect = rect.expand(PADDING);
    let callback = eframe::egui_glow::CallbackFn::new(move |_info, painter| {
        renderer.paint(painter.gl(), rect.size(), offset);
    });

    ui.painter().add(egui::PaintCallback {
        rect,
        callback: Arc::new(callback),
    });
}

fn compile_shader(
    gl: &glow::Context,
    shader_type: u32,
    source: &str,
) -> Result<glow::Shader, String> {
    unsafe {
        let shader = gl.create_shader(shader_type)?;

        gl.shader_source(shader, source);
        gl.compile_shader(shader);

        if !gl.get_shader_compile_status(shader) {
            let error = gl.get_shader_info_log(shader);
            gl.delete_shader(shader);
            return Err(error);
        }

        Ok(shader)
    }
}
