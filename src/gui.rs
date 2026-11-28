// src/gui.rs
// GUI per DenseKick usando Vizia (incluso in nih-plug-vizia)

use crate::params::{KickParams, NoiseTypeParam, PresetParam};
use nih_plug::prelude::Editor;
use nih_plug_vizia::vizia::prelude::*;
use nih_plug_vizia::vizia::vg::Paint;
use nih_plug_vizia::create_vizia_editor;
use std::sync::Arc;

pub struct DenseKickGui {
    params: Arc<KickParams>,
    // Cache per visualizzazione health meter
    health_text: String,
    clipped_count: u32,
    anomaly_count: u32,
}

impl DenseKickGui {
    pub fn new(params: Arc<KickParams>) -> Self {
        Self {
            params,
            health_text: \"Nominal\".to_string(),
            clipped_count: 0,
            anomaly_count: 0,
        }
    }
}

impl Editor for DenseKickGui {
    fn spawn(
        self: Box<Self>,
        _async_executor: AsyncExecutor<Self>,
        _parent: Option<RawWindowHandle>,
    ) -> Box<dyn EditorInstance> {
        // Vizia editor creation
        Box::new(ViziaEditorInstance::new(self))
    }
}

// Vizia editor instance wrapper
struct ViziaEditorInstance {
    gui: DenseKickGui,
}

impl ViziaEditorInstance {
    fn new(gui: DenseKickGui) -> Self {
        Self { gui }
    }
}

impl EditorInstance for ViziaEditorInstance {
    fn run(&mut self) {
        // Create Vizia application
        let cx = &mut Context::default();
        build_gui(cx, self.gui.params.clone());
        style(cx);
        
        Application::new(cx, |cx| {
            build_gui(cx, self.gui.params.clone());
            style(cx);
        }).run();
    }

    fn close(&mut self) {
        // Cleanup if needed
    }
}

pub struct DenseKickGui {
    params: Arc<KickParams>,
    // Cache per visualizzazione health meter
    health_text: String,
    clipped_count: u32,
    anomaly_count: u32,
}

impl DenseKickGui {
    pub fn new(params: Arc<KickParams>) -> Self {
        Self {
            params,
            health_text: \"Nominal\".to_string(),
            clipped_count: 0,
            anomaly_count: 0,
        }
    }
}

impl View for DenseKickGui {
    fn element(&self) -> Option<&'static str> {
        Some(\"densekick-gui\")
    }

    fn draw(&self, cx: &mut DrawContext, canvas: &mut Canvas) {
        // Background
        let bounds = cx.bounds();
        let bg_color = Color::rgb(30, 30, 35);
        canvas.fill_rect(bounds, &Paint::color(bg_color));

        // Titolo
        canvas.draw_text(
            &TextSpan::new(\"DenseKick\")
                .font_family(\"sans-serif\")
                .font_size(24.0)
                .color(Color::white()),
            bounds.top_left() + Vec2::new(20.0, 20.0),
        );

        // Subtitle
        canvas.draw_text(
            &TextSpan::new(\"Kick Synthesizer \u{2022} Dense-Armor Safety\")
                .font_family(\"sans-serif\")
                .font_size(11.0)
                .color(Color::rgb(150, 150, 160)),
            bounds.top_left() + Vec2::new(20.0, 50.0),
        );
    }
}

// Widget parametro generico
fn param_slider(cx: &mut Context, label: &str, param: &FloatParam, normalized: f32) {
    HStack::new(cx, |cx| {
        Label::new(cx, label).class(\"param-label\");
        Slider::new(cx, param.clone())
            .min(0.0)
            .max(1.0)
            .on_chmove(|cx, val| {
                param.set_normalized(val);
            });
        Label::new(cx, format!(\"{:.1}\", param.value())).class(\"param-value\");
    })
    .class(\"param-row\");
}

// Main GUI builder
pub fn build_gui(cx: &mut Context, params: Arc<KickParams>) {
    VStack::new(cx, |cx| {
        // Header
        HStack::new(cx, |cx| {
            Label::new(cx, \"DenseKick\")
                .font_size(28.0)
                .color(Color::white())
                .class(\"title\");
            Label::new(cx, \"v0.1.0\")
                .font_size(12.0)
                .color(Color::rgb(120, 120, 130))
                .class(\"version\");
        })
        .class(\"header\");

        // Preset selector
        HStack::new(cx, |cx| {
            Label::new(cx, \"Preset:\").class(\"section-label\");
            ComboBox::new(cx, params.preset.clone()).on_select(|cx, val| {
                params.apply_preset(val);
            });
        })
        .class(\"preset-row\");

        // --- PITCH SECTION ---
        Label::new(cx, \"PITCH\").class(\"section-title\");
        VStack::new(cx, |cx| {
            param_slider(
                cx,
                \"Start Freq\",
                &params.pitch_start,
                params.pitch_start.normalized_value(),
            );
            param_slider(
                cx,
                \"Drop (semitones)\",
                &params.pitch_drop,
                params.pitch_drop.normalized_value(),
            );
            param_slider(
                cx,
                \"Pitch Decay\",
                &params.pitch_decay,
                params.pitch_decay.normalized_value(),
            );
        })
        .class(\"section\");

        // --- AMP ENVELOPE ---
        Label::new(cx, \"AMP ENVELOPE\").class(\"section-title\");
        VStack::new(cx, |cx| {
            param_slider(
                cx,
                \"Attack\",
                &params.attack,
                params.attack.normalized_value(),
            );
            param_slider(cx, \"Decay\", &params.decay, params.decay.normalized_value());
            param_slider(
                cx,
                \"Release\",
                &params.release,
                params.release.normalized_value(),
            );
        })
        .class(\"section\");

        // --- FILTER ---
        Label::new(cx, \"FILTER\").class(\"section-title\");
        VStack::new(cx, |cx| {
            param_slider(
                cx,
                \"Frequency\",
                &params.filter_freq,
                params.filter_freq.normalized_value(),
            );
            param_slider(
                cx,
                \"Q\",
                &params.filter_q,
                params.filter_q.normalized_value(),
            );
            param_slider(
                cx,
                \"Env Amount\",
                &params.filter_env_amt,
                params.filter_env_amt.normalized_value(),
            );
        })
        .class(\"section\");

        // --- NOISE ---
        Label::new(cx, \"NOISE\").class(\"section-title\");
        VStack::new(cx, |cx| {
            HStack::new(cx, |cx| {
                Label::new(cx, \"Type:\").class(\"param-label\");
                ComboBox::new(cx, params.noise_type.clone());
            })
            .class(\"param-row\");
            param_slider(
                cx,
                \"Mix\",
                &params.noise_mix,
                params.noise_mix.normalized_value(),
            );
            param_slider(
                cx,
                \"Decay\",
                &params.noise_decay,
                params.noise_decay.normalized_value(),
            );
        })
        .class(\"section\");

        // --- OUTPUT ---
        Label::new(cx, \"OUTPUT\").class(\"section-title\");
        VStack::new(cx, |cx| {
            param_slider(cx, \"Drive\", &params.drive, params.drive.normalized_value());
            param_slider(
                cx,
                \"Output Gain\",
                &params.output_gain,
                params.output_gain.normalized_value(),
            );
        })
        .class(\"section\");

        // --- SAFETY MONITOR ---
        Label::new(cx, \"SAFETY MONITOR (Dense-Armor)\").class(\"section-title\");
        VStack::new(cx, |cx| {
            HStack::new(cx, |cx| {
                Checkbox::new(cx, params.safety_enabled.clone());
                Label::new(cx, \"Enable Safety Guard\").class(\"checkbox-label\");
            })
            .class(\"checkbox-row\");

            HStack::new(cx, |cx| {
                Label::new(cx, \"Health:\").class(\"monitor-label\");
                Label::new(cx, \"Nominal\")
                    .id(\"health-display\")
                    .color(Color::rgb(80, 200, 120))
                    .class(\"health-value\");
                Label::new(cx, \"| Clipped: 0\").class(\"monitor-label\");
                Label::new(cx, \"| Anomalies: 0\").class(\"monitor-label\");
            })
            .class(\"monitor-row\");
        })
        .class(\"section safety-section\");
    })
    .class(\"main-container\");
}

// CSS-in-Rust styles (Vizia usa styling simile CSS)
pub fn style(cx: &mut Context) {
    cx.add_stylesheet(include_str!(\"style.css\"))
        .expect(\"Failed to load stylesheet\");
}
