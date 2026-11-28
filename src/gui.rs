// src/gui.rs
// GUI per DenseKick usando Vizia (incluso in nih-plug-vizia)

use crate::params::{KickParams, NoiseTypeParam, PresetParam};
use nih_plug::prelude::Editor;
use nih_plug_vizia::create_vizia_editor;
use nih_plug_vizia::vizia::prelude::*;
use nih_plug_vizia::vizia::vg::Paint;
use std::sync::Arc;

pub struct DenseKickGui {
    params: Arc<KickParams>,
    health_text: String,
    clipped_count: u32,
    anomaly_count: u32,
}

impl DenseKickGui {
    pub fn new(params: Arc<KickParams>) -> Self {
        Self {
            params,
            health_text: "Nominal".to_string(),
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
        Box::new(ViziaEditorInstance::new(self))
    }
}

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
        let cx = &mut Context::default();
        build_gui(cx, self.gui.params.clone());
        style(cx);

        Application::new(cx, |cx| {
            build_gui(cx, self.gui.params.clone());
            style(cx);
        })
        .run();
    }

    fn close(&mut self) {}
}

fn param_slider(cx: &mut Context, label: &str, param: &FloatParam, normalized: f32) {
    HStack::new(cx, |cx| {
        Label::new(cx, label).class("param-label");
        Slider::new(cx, param.clone())
            .min(0.0)
            .max(1.0)
            .on_chmove(|cx, val| {
                param.set_normalized(val);
            });
        Label::new(cx, format!("{:.1}", param.value())).class("param-value");
    })
    .class("param-row");
}

pub fn build_gui(cx: &mut Context, params: Arc<KickParams>) {
    VStack::new(cx, |cx| {
        HStack::new(cx, |cx| {
            Label::new(cx, "DenseKick")
                .font_size(28.0)
                .color(Color::white())
                .class("title");
            Label::new(cx, "v0.1.0")
                .font_size(12.0)
                .color(Color::rgb(120, 120, 130))
                .class("version");
        })
        .class("header");

        HStack::new(cx, |cx| {
            Label::new(cx, "Preset:").class("section-label");
            ComboBox::new(cx, params.preset.clone()).on_select(|cx, val| {
                params.apply_preset(val);
            });
        })
        .class("preset-row");

        Label::new(cx, "PITCH").class("section-title");
        VStack::new(cx, |cx| {
            param_slider(
                cx,
                "Start Freq",
                &params.pitch_start,
                params.pitch_start.normalized_value(),
            );
            param_slider(
                cx,
                "Drop (semitones)",
                &params.pitch_drop,
                params.pitch_drop.normalized_value(),
            );
            param_slider(
                cx,
                "Pitch Decay",
                &params.pitch_decay,
                params.pitch_decay.normalized_value(),
            );
        })
        .class("section");

        Label::new(cx, "AMP ENVELOPE").class("section-title");
        VStack::new(cx, |cx| {
            param_slider(
                cx,
                "Attack",
                &params.attack,
                params.attack.normalized_value(),
            );
            param_slider(cx, "Decay", &params.decay, params.decay.normalized_value());
            param_slider(
                cx,
                "Release",
                &params.release,
                params.release.normalized_value(),
            );
        })
        .class("section");

        Label::new(cx, "FILTER").class("section-title");
        VStack::new(cx, |cx| {
            param_slider(
                cx,
                "Frequency",
                &params.filter_freq,
                params.filter_freq.normalized_value(),
            );
            param_slider(
                cx,
                "Q",
                &params.filter_q,
                params.filter_q.normalized_value(),
            );
            param_slider(
                cx,
                "Env Amount",
                &params.filter_env_amt,
                params.filter_env_amt.normalized_value(),
            );
        })
        .class("section");

        Label::new(cx, "NOISE").class("section-title");
        VStack::new(cx, |cx| {
            HStack::new(cx, |cx| {
                Label::new(cx, "Type:").class("param-label");
                ComboBox::new(cx, params.noise_type.clone());
            })
            .class("param-row");
            param_slider(
                cx,
                "Mix",
                &params.noise_mix,
                params.noise_mix.normalized_value(),
            );
            param_slider(
                cx,
                "Decay",
                &params.noise_decay,
                params.noise_decay.normalized_value(),
            );
        })
        .class("section");

        Label::new(cx, "OUTPUT").class("section-title");
        VStack::new(cx, |cx| {
            param_slider(cx, "Drive", &params.drive, params.drive.normalized_value());
            param_slider(
                cx,
                "Output Gain",
                &params.output_gain,
                params.output_gain.normalized_value(),
            );
        })
        .class("section");

        Label::new(cx, "SAFETY MONITOR (Dense-Armor)").class("section-title");
        VStack::new(cx, |cx| {
            HStack::new(cx, |cx| {
                Checkbox::new(cx, params.safety_enabled.clone());
                Label::new(cx, "Enable Safety Guard").class("checkbox-label");
            })
            .class("checkbox-row");

            HStack::new(cx, |cx| {
                Label::new(cx, "Health:").class("monitor-label");
                Label::new(cx, "Nominal")
                    .id("health-display")
                    .color(Color::rgb(80, 200, 120))
                    .class("health-value");
                Label::new(cx, "| Clipped: 0").class("monitor-label");
                Label::new(cx, "| Anomalies: 0").class("monitor-label");
            })
            .class("monitor-row");
        })
        .class("section safety-section");
    })
    .class("main-container");
}

pub fn style(cx: &mut Context) {
    cx.add_stylesheet(include_str!("style.css"))
        .expect("Failed to load stylesheet");
}
