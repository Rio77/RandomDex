use crate::state::AppState;
use gloo_timers::future::TimeoutFuture;
use leptos::prelude::GetUntracked;
use randomdex_core::Creature;
use std::collections::HashMap;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::spawn_local;
use web_sys::{CanvasRenderingContext2d, HtmlAnchorElement, HtmlCanvasElement, HtmlImageElement};

/// Loads an image with `crossOrigin = "anonymous"` with a timeout so PNG export never hangs or taints canvas.
async fn load_cors_image(url: &str) -> Option<HtmlImageElement> {
    let img = HtmlImageElement::new().ok()?;
    img.set_cross_origin(Some("anonymous"));
    let loaded = std::rc::Rc::new(std::cell::Cell::new(0i8)); // 0=pending, 1=ok, -1=err

    let l_ok = loaded.clone();
    let on_load = Closure::<dyn FnMut()>::new(move || l_ok.set(1));
    let l_err = loaded.clone();
    let on_err = Closure::<dyn FnMut()>::new(move || l_err.set(-1));

    img.set_onload(Some(on_load.as_ref().unchecked_ref()));
    img.set_onerror(Some(on_err.as_ref().unchecked_ref()));
    img.set_src(url);

    let mut waited = 0;
    while loaded.get() == 0 && waited < 4500 {
        TimeoutFuture::new(50).await;
        waited += 50;
    }

    img.set_onload(None);
    img.set_onerror(None);
    drop(on_load);
    drop(on_err);

    if loaded.get() == 1 && img.natural_width() > 0 {
        Some(img)
    } else {
        None
    }
}

/// Simple bucket quantization to extract 5 vibrant dominant hex colors from an image.
fn extract_palette_from_image(img: &HtmlImageElement) -> Option<Vec<String>> {
    let doc = web_sys::window()?.document()?;
    let canvas: HtmlCanvasElement = doc.create_element("canvas").ok()?.dyn_into().ok()?;
    canvas.set_width(48);
    canvas.set_height(48);
    let ctx: CanvasRenderingContext2d = canvas.get_context("2d").ok()??.dyn_into().ok()?;
    ctx.draw_image_with_html_image_element_and_dw_and_dh(img, 0.0, 0.0, 48.0, 48.0)
        .ok()?;
    let data = ctx.get_image_data(0.0, 0.0, 48.0, 48.0).ok()?.data();

    let mut buckets: HashMap<(u8, u8, u8), usize> = HashMap::new();
    let mut i = 0;
    while i + 3 < data.len() {
        let r = data[i];
        let g = data[i + 1];
        let b = data[i + 2];
        let a = data[i + 3];
        i += 4;
        if a < 180 {
            continue;
        }
        // Skip extreme pure black/white background noise
        let max_c = r.max(g).max(b);
        let min_c = r.min(g).min(b);
        if max_c < 24 || (min_c > 240 && max_c > 245) {
            continue;
        }
        let key = ((r / 24) * 24, (g / 24) * 24, (b / 24) * 24);
        *buckets.entry(key).or_default() += 1;
    }

    let mut sorted: Vec<_> = buckets.into_iter().collect();
    sorted.sort_by(|a, b| b.1.cmp(&a.1));

    let mut chosen: Vec<(u8, u8, u8)> = Vec::new();
    for ((r, g, b), _) in sorted {
        let distinct = chosen.iter().all(|&(cr, cg, cb)| {
            let dr = r as i32 - cr as i32;
            let dg = g as i32 - cg as i32;
            let db = b as i32 - cb as i32;
            (dr * dr + dg * dg + db * db) > 1800
        });
        if distinct {
            chosen.push((r, g, b));
            if chosen.len() >= 5 {
                break;
            }
        }
    }

    if chosen.is_empty() {
        None
    } else {
        Some(
            chosen
                .into_iter()
                .map(|(r, g, b)| format!("#{r:02x}{g:02x}{b:02x}"))
                .collect(),
        )
    }
}

pub fn export_reference_sheet_png(state: AppState) {
    state.show_toast("Generando lámina de referencias PNG...".into());

    spawn_local(async move {
        let Some(doc) = web_sys::window().and_then(|w| w.document()) else { return };
        let bp = state.blueprint.get_untracked();
        let ygo_base = state.ygo_base_url.get_untracked();
        let ygo_direct = state.ygo_allow_direct_preview.get_untracked();

        let cols = 4usize;
        let card_w = 340.0;
        let card_h = 330.0;
        let gap = 24.0;
        let pad = 48.0;
        let header_h = 128.0;
        let palette_h = 138.0;

        let slot_count = bp.slots.len().max(1);
        let rows = (slot_count + cols - 1) / cols;
        let width = pad * 2.0 + cols as f64 * card_w + (cols - 1) as f64 * gap;
        let height = header_h + rows as f64 * card_h + (rows.saturating_sub(1)) as f64 * gap + palette_h + pad;

        let Ok(el) = doc.create_element("canvas") else { return };
        let Ok(canvas) = el.dyn_into::<HtmlCanvasElement>() else { return };
        canvas.set_width(width as u32);
        canvas.set_height(height as u32);
        let Ok(Some(ctx_obj)) = canvas.get_context("2d") else { return };
        let Ok(ctx) = ctx_obj.dyn_into::<CanvasRenderingContext2d>() else { return };

        // Background
        ctx.set_fill_style_str("#07090f");
        ctx.fill_rect(0.0, 0.0, width, height);

        // Header
        ctx.set_fill_style_str("#f1f5f9");
        ctx.set_font("700 40px 'Space Grotesk', system-ui, sans-serif");
        let _ = ctx.fill_text(&bp.name, pad, 64.0);

        ctx.set_fill_style_str("#94a3b8");
        ctx.set_font("500 18px 'JetBrains Mono', monospace");
        let subtitle = format!(
            "RandomDex V2 · {} · {} partes · Seed {}",
            bp.template.display_name(),
            bp.slots.len(),
            bp.seed
        );
        let _ = ctx.fill_text(&subtitle, pad, 98.0);

        // Divider
        ctx.set_fill_style_str("rgba(148,163,184,0.22)");
        ctx.fill_rect(pad, 114.0, width - pad * 2.0, 2.0);

        // Try loading images and extracting palette from Color slot (or first assigned slot)
        let mut palette_colors: Option<Vec<String>> = None;
        let mut fallback_creature: Option<Creature> = None;

        for (i, slot) in bp.slots.iter().enumerate() {
            let col = i % cols;
            let row = i / cols;
            let x = pad + col as f64 * (card_w + gap);
            let y = header_h + 18.0 + row as f64 * (card_h + gap);

            // Card background
            ctx.set_fill_style_str("#0e131f");
            ctx.fill_rect(x, y, card_w, card_h);
            ctx.set_stroke_style_str("rgba(148,163,184,0.24)");
            ctx.set_line_width(1.5);
            ctx.stroke_rect(x, y, card_w, card_h);

            // Slot label
            ctx.set_fill_style_str("#38bdf8");
            ctx.set_font("700 15px 'JetBrains Mono', monospace");
            let _ = ctx.fill_text(&slot.label.to_uppercase(), x + 16.0, y + 28.0);

            let creature = slot
                .creature_id
                .as_deref()
                .and_then(|id| state.get_creature_by_id(id));

            if let Some(c) = creature {
                let is_color_slot = slot.label.to_lowercase().contains("color")
                    || slot.label.to_lowercase().contains("paleta");
                if is_color_slot || fallback_creature.is_none() {
                    fallback_creature = Some(c.clone());
                }

                // Accent bar
                ctx.set_fill_style_str(c.franchise.accent_color());
                ctx.fill_rect(x, y, card_w, 4.0);

                let img_url = c.resolve_image_url(&ygo_base, slot.shiny, ygo_direct);
                let loaded = if let Some(ref u) = img_url {
                    load_cors_image(u).await
                } else {
                    None
                };

                if let Some(ref img) = loaded {
                    if is_color_slot || palette_colors.is_none() {
                        if let Some(pal) = extract_palette_from_image(img) {
                            if is_color_slot {
                                palette_colors = Some(pal);
                            } else if palette_colors.is_none() {
                                palette_colors = Some(pal);
                            }
                        }
                    }

                    // Draw image centered with aspect ratio preservation
                    let box_x = x + 16.0;
                    let box_y = y + 40.0;
                    let box_w = card_w - 32.0;
                    let box_h = 205.0;
                    let nw = img.natural_width() as f64;
                    let nh = img.natural_height() as f64;
                    let scale = (box_w / nw).min(box_h / nh);
                    let dw = nw * scale;
                    let dh = nh * scale;
                    let dx = box_x + (box_w - dw) / 2.0;
                    let dy = box_y + (box_h - dh) / 2.0;
                    let _ = ctx.draw_image_with_html_image_element_and_dw_and_dh(img, dx, dy, dw, dh);
                } else {
                    // Graceful monogram card if CORS prevents canvas draw
                    ctx.set_fill_style_str("#151c2d");
                    ctx.fill_rect(x + 24.0, y + 48.0, card_w - 48.0, 185.0);
                    ctx.set_fill_style_str(c.franchise.accent_color());
                    ctx.set_font("700 44px 'Space Grotesk', system-ui, sans-serif");
                    let _ = ctx.fill_text(c.franchise.short_badge(), x + 100.0, y + 150.0);
                    ctx.set_fill_style_str("#64748b");
                    ctx.set_font("500 12px 'JetBrains Mono', monospace");
                    let _ = ctx.fill_text("Vista sin CORS", x + 115.0, y + 185.0);
                }

                // Creature Name & Franchise
                ctx.set_fill_style_str("#f8fafc");
                ctx.set_font("700 19px 'Inter', system-ui, sans-serif");
                let display_name = if slot.shiny {
                    format!("✨ {}", c.name)
                } else {
                    c.name.clone()
                };
                let name_trunc = truncate(&display_name, 26);
                let _ = ctx.fill_text(&name_trunc, x + 16.0, y + 272.0);

                ctx.set_fill_style_str("#94a3b8");
                ctx.set_font("500 13px 'JetBrains Mono', monospace");
                let meta = format!(
                    "{} {}",
                    c.franchise.display_name(),
                    c.dex_number.as_deref().unwrap_or("")
                );
                let _ = ctx.fill_text(&truncate(&meta, 32), x + 16.0, y + 294.0);

                if !slot.note.trim().is_empty() {
                    ctx.set_fill_style_str("#7dd3fc");
                    ctx.set_font("italic 13px 'Inter', system-ui, sans-serif");
                    let _ = ctx.fill_text(&truncate(&slot.note, 34), x + 16.0, y + 315.0);
                }
            } else {
                ctx.set_fill_style_str("#475569");
                ctx.set_font("500 16px 'Inter', system-ui, sans-serif");
                let _ = ctx.fill_text("(Slot vacío)", x + 120.0, y + 170.0);
            }
        }

        // Palette Strip at the bottom
        let pal_y = height - palette_h + 18.0;
        ctx.set_fill_style_str("#94a3b8");
        ctx.set_font("700 16px 'JetBrains Mono', monospace");
        let _ = ctx.fill_text("PALETA DE COLOR EXTRAÍDA", pad, pal_y);

        let final_palette = palette_colors
            .or_else(|| fallback_creature.as_ref().map(|c| c.palette_fallback()))
            .unwrap_or_else(|| {
                vec![
                    "#38bdf8".into(),
                    "#818cf8".into(),
                    "#c084fc".into(),
                    "#34d399".into(),
                    "#facc15".into(),
                ]
            });

        let swatch_w = (width - pad * 2.0 - gap * 4.0) / 5.0;
        for (i, hex) in final_palette.iter().take(5).enumerate() {
            let sx = pad + i as f64 * (swatch_w + gap);
            let sy = pal_y + 16.0;
            ctx.set_fill_style_str(hex);
            ctx.fill_rect(sx, sy, swatch_w, 56.0);
            ctx.set_stroke_style_str("rgba(255,255,255,0.2)");
            ctx.stroke_rect(sx, sy, swatch_w, 56.0);

            ctx.set_fill_style_str("#e2e8f0");
            ctx.set_font("600 15px 'JetBrains Mono', monospace");
            let _ = ctx.fill_text(&hex.to_uppercase(), sx, sy + 76.0);
        }

        if let Ok(data_url) = canvas.to_data_url_with_type("image/png") {
            let slug = bp
                .name
                .to_lowercase()
                .replace(|c: char| !c.is_alphanumeric(), "-");
            let filename = format!("randomdex-{slug}.png");

            // Use native Android bridge when running inside the RandomDex Android APK
            if let Some(win) = web_sys::window() {
                if let Ok(bridge) = js_sys::Reflect::get(&win, &"AndroidBridge".into()) {
                    if !bridge.is_undefined() && !bridge.is_null() {
                        if let Ok(save_fn) = js_sys::Reflect::get(&bridge, &"savePngBase64".into()) {
                            if let Ok(func) = save_fn.dyn_into::<js_sys::Function>() {
                                let _ = func.call2(&bridge, &filename.into(), &data_url.into());
                                return;
                            }
                        }
                    }
                }
            }

            if let Ok(a_el) = doc.create_element("a") {
                if let Ok(a) = a_el.dyn_into::<HtmlAnchorElement>() {
                    a.set_href(&data_url);
                    a.set_download(&filename);
                    a.click();
                    state.show_toast("Lámina PNG descargada".into());
                }
            }
        } else {
            state.show_toast("No se pudo exportar la imagen PNG".into());
        }
    });
}

fn truncate(s: &str, max_chars: usize) -> String {
    let chars: Vec<char> = s.chars().collect();
    if chars.len() <= max_chars {
        s.to_string()
    } else {
        let mut out: String = chars[..max_chars.saturating_sub(1)].iter().collect();
        out.push('…');
        out
    }
}
