use randomdex_core::Franchise;
use web_sys::{AudioContext, OscillatorType};

/// Procedural Web Audio API sound effects (zero external MP3 assets needed).
pub fn play_reel_ticks(enabled: bool, duration_ms: f64) {
    if !enabled {
        return;
    }
    let Ok(ctx) = AudioContext::new() else { return };
    let now = ctx.current_time();
    let total_sec = duration_ms / 1000.0;
    let ticks = 18usize;

    for i in 0..ticks {
        let t_norm = i as f64 / ticks as f64;
        // Ease-out spacing matches the horizontal reel deceleration curve
        let offset = t_norm.powf(2.1) * total_sec;
        let freq = 520.0 + (i as f64 * 18.0);
        schedule_tone(&ctx, now + offset, 0.032, freq, 0.04, OscillatorType::Triangle);
    }
}

pub fn play_reveal_chime(enabled: bool, franchise: Franchise) {
    if !enabled {
        return;
    }
    let Ok(ctx) = AudioContext::new() else { return };
    let now = ctx.current_time();
    let notes: [f64; 3] = match franchise {
        Franchise::Pokemon => [523.25, 659.25, 783.99],
        Franchise::Digimon => [440.0, 659.25, 880.0],
        Franchise::YuGiOh => [392.0, 493.88, 783.99],
        Franchise::Medabots => [587.33, 739.99, 880.0],
        Franchise::MonsterHunter => [329.63, 493.88, 659.25],
    };
    for (idx, freq) in notes.iter().enumerate() {
        schedule_tone(
            &ctx,
            now + idx as f64 * 0.065,
            0.28,
            *freq,
            0.055,
            OscillatorType::Sine,
        );
    }
}

fn schedule_tone(
    ctx: &AudioContext,
    start: f64,
    dur: f64,
    freq: f64,
    peak_gain: f64,
    kind: OscillatorType,
) {
    let Ok(osc) = ctx.create_oscillator() else { return };
    let Ok(gain) = ctx.create_gain() else { return };
    osc.set_type(kind);
    let _ = osc.frequency().set_value_at_time(freq as f32, start);
    let _ = gain.gain().set_value_at_time(0.0001, start);
    let _ = gain.gain().linear_ramp_to_value_at_time(peak_gain as f32, start + 0.008);
    let _ = gain.gain().exponential_ramp_to_value_at_time(0.0001, start + dur);
    let _ = osc.connect_with_audio_node(&gain);
    let _ = gain.connect_with_audio_node(&ctx.destination());
    let _ = osc.start_with_when(start);
    let _ = osc.stop_with_when(start + dur + 0.02);
}
