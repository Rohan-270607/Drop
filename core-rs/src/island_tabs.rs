use super::*;
use crate::island_icons::{
    draw_bgra_thumb_rounded, draw_bluetooth_icon, draw_mic_icon, draw_moon_icon, draw_next_icon, draw_pause_bars,
    draw_play_triangle, draw_prev_icon, draw_speaker_icon, draw_sun_icon, draw_wifi_icon,
    fill_circle,
    fill_rounded_rect, fill_squircle_rect, stroke_arc_ring, stroke_circle, stroke_polyline,
    stroke_rounded_rect, stroke_squircle_rect,
};
use windows::Foundation::Numerics::Matrix3x2;
use windows::Win32::Graphics::Direct2D::Common::{
    D2D1_BORDER_MODE_SOFT, D2D1_COMPOSITE_MODE_SOURCE_OVER,
};
use windows::Win32::Graphics::Direct2D::{
    ID2D1Bitmap1, ID2D1DeviceContext, ID2D1Effect, ID2D1Factory, D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
    D2D1_GAUSSIANBLUR_PROP_BORDER_MODE, D2D1_GAUSSIANBLUR_PROP_STANDARD_DEVIATION,
    D2D1_INTERPOLATION_MODE_LINEAR, D2D1_LAYER_OPTIONS_NONE, D2D1_LAYER_PARAMETERS,
    D2D1_PROPERTY_TYPE_ENUM, D2D1_PROPERTY_TYPE_FLOAT,
};

fn fmt_total_or_remaining(pos: f64, dur: f64) -> String {
    if dur <= 0.1 {
        let _ = pos;
        return "0:00".to_string();
    }
    let s = dur.max(0.0).floor() as u64;
    format!("{}:{:02}", s / 60, s % 60)
}

fn fmt_elapsed(pos: f64) -> String {
    let s = pos.max(0.0).floor() as u64;
    format!("{}:{:02}", s / 60, s % 60)
}

impl IslandInner {
    pub(super) fn boosted_art_accent(&self, fallback: D2D1_COLOR_F) -> D2D1_COLOR_F {
        if self.decoded_art.is_some() {
            let max_c = self.art_tint.r.max(self.art_tint.g).max(self.art_tint.b);
            if max_c > 0.16 {
                let boost = (0.94 / max_c).clamp(1.0, 1.9);
                return D2D1_COLOR_F {
                    r: (self.art_tint.r * boost).min(1.0),
                    g: (self.art_tint.g * boost).min(1.0),
                    b: (self.art_tint.b * boost).min(1.0),
                    a: 1.0,
                };
            }
        }
        fallback
    }

    pub(super) unsafe fn draw_music_tab_v2(
        &mut self,
        d2d: &ID2D1Factory,
        rt: &ID2D1RenderTarget,
        dwrite: &IDWriteFactory,
        gpu_art_blur: Option<(&ID2D1DeviceContext, &ID2D1Effect, &ID2D1Bitmap1)>,
        bx: f32,
        bw: f32,
        bh: f32,
        fg: D2D1_COLOR_F,
        muted: D2D1_COLOR_F,
        accent: D2D1_COLOR_F,
        subtle_pill: D2D1_COLOR_F,
        _active_pill: D2D1_COLOR_F,
        _active_text: D2D1_COLOR_F,
    ) {
        let is_paper = crate::finishes::is_light(&self.config.theme);
        let is_glass = crate::glass_material::is_glass_surface(&self.config.theme);
        let track_col = if is_paper {
            hex_color("#000000", 0.14)
        } else {
            hex_color("#FFFFFF", 0.20)
        };

        // Subtle ambient album-art tint ONLY on opaque Obsidian/Graphite modes
        if !is_glass {
            if let Some((dc, blur, bmp)) = gpu_art_blur {
                if self.media.status != "Idle" {
                    blur.SetInput(0, bmp, true);
                    let std_dev: f32 = 26.0;
                    let _ = blur.SetValue(
                        D2D1_GAUSSIANBLUR_PROP_STANDARD_DEVIATION.0 as u32,
                        D2D1_PROPERTY_TYPE_FLOAT,
                        &std_dev.to_ne_bytes(),
                    );
                    let bm_soft: u32 = D2D1_BORDER_MODE_SOFT.0 as u32;
                    let _ = blur.SetValue(
                        D2D1_GAUSSIANBLUR_PROP_BORDER_MODE.0 as u32,
                        D2D1_PROPERTY_TYPE_ENUM,
                        &bm_soft.to_ne_bytes(),
                    );
                    if let Ok(out_img) = blur.GetOutput() {
                        let bsz = bmp.GetSize();
                        let sx = (bw / bsz.width.max(1.0)).max(0.5);
                        let sy = (bh / bsz.height.max(1.0)).max(0.5);
                        let mut prev_tf = Matrix3x2::default();
                        dc.GetTransform(&mut prev_tf);
                        let lp = D2D1_LAYER_PARAMETERS {
                            contentBounds: D2D_RECT_F {
                                left: bx,
                                top: 0.0,
                                right: bx + bw,
                                bottom: bh,
                            },
                            geometricMask: std::mem::ManuallyDrop::new(None),
                            maskAntialiasMode: D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
                            maskTransform: Matrix3x2::identity(),
                            opacity: 0.12,
                            opacityBrush: std::mem::ManuallyDrop::new(None),
                            layerOptions: D2D1_LAYER_OPTIONS_NONE,
                        };
                        rt.PushLayer(&lp, None);
                        let xf = Matrix3x2 {
                            M11: sx,
                            M12: 0.0,
                            M21: 0.0,
                            M22: sy,
                            M31: bx,
                            M32: 0.0,
                        };
                        dc.SetTransform(&(xf * prev_tf));
                        dc.DrawImage(
                            &out_img,
                            None,
                            None,
                            D2D1_INTERPOLATION_MODE_LINEAR,
                            D2D1_COMPOSITE_MODE_SOURCE_OVER,
                        );
                        dc.SetTransform(&prev_tf);
                        rt.PopLayer();
                    }
                }
            }
        }

        let (dy0, op0) = self.stagger_tier(0);
        let (dy1, op1) = self.stagger_tier(30);
        let (dy2, op2) = self.stagger_tier(55);

        // Tier 0: artwork, title and one quiet line under it
        let pad = 20.0;
        let art_size = 50.0;
        let art_x = bx + pad;
        let art_y = 14.0 + dy0;
        let art_rect = D2D_RECT_F {
            left: art_x,
            top: art_y,
            right: art_x + art_size,
            bottom: art_y + art_size,
        };
        if let Some(ref art) = self.decoded_art {
            draw_bgra_thumb_rounded(d2d, rt, art, art_rect, 11.0);
        } else {
            fill_squircle_rect(d2d, rt, art_x, art_y, art_size, art_size, 11.0, subtle_pill);
            fill_circle(
                rt,
                art_x + 25.0,
                art_y + 25.0,
                8.0,
                D2D1_COLOR_F { a: 0.35 * op0, ..muted },
            );
        }
        stroke_squircle_rect(
            d2d,
            rt,
            art_x,
            art_y,
            art_size,
            art_size,
            11.0,
            0.75,
            if is_paper {
                hex_color("#000000", 0.12 * op0)
            } else {
                hex_color("#FFFFFF", 0.16 * op0)
            },
        );

        let info_x = art_x + art_size + 14.0;
        let info_w = (bw - pad * 2.0 - art_size - 14.0).max(120.0);
        let title_str = if self.media.title.is_empty() {
            "Nothing playing"
        } else {
            self.media.title.as_str()
        };
        // With lyrics on, the current line takes the artist's place while it plays.
        let is_playing = self.media.status == "Playing";
        let lyric = if self.config.lyrics_enabled && is_playing {
            self.media
                .current_lyric_line()
                .map(|(_, line, _)| line)
                .filter(|line| !line.trim().is_empty())
        } else {
            None
        };
        let artist_str = lyric.unwrap_or(self.media.artist.as_str());
        let artist_col = D2D1_COLOR_F {
            a: muted.a * op0,
            ..muted
        };
        draw_text_aligned_ex(
            rt,
            dwrite,
            title_str,
            info_x,
            art_y + 2.0,
            info_w,
            22.0,
            &self.ui_font,
            15.5,
            600,
            D2D1_COLOR_F { a: fg.a * op0, ..fg },
            DWRITE_TEXT_ALIGNMENT_LEADING,
            false,
            Some(-0.012),
        );
        draw_text_aligned_ex(
            rt,
            dwrite,
            artist_str,
            info_x,
            art_y + 25.0,
            info_w,
            18.0,
            &self.ui_font,
            13.0,
            400,
            artist_col,
            DWRITE_TEXT_ALIGNMENT_LEADING,
            false,
            Some(-0.010),
        );

        // Tier 1: scrubber + timestamps
        let pos = self.media.effective_position_sec();
        let dur = self.media.duration_sec;
        let frac = if dur > 0.1 {
            (pos / dur).clamp(0.0, 1.0) as f32
        } else {
            0.0
        };

        let scrub_y = 86.0 + dy1;
        let time_w = 38.0;
        let time_col = D2D1_COLOR_F {
            a: muted.a * op1,
            ..muted
        };
        draw_text_aligned_ex(
            rt,
            dwrite,
            &fmt_elapsed(pos),
            bx + pad,
            scrub_y - 8.0,
            time_w,
            16.0,
            &self.ui_font,
            11.5,
            500,
            time_col,
            DWRITE_TEXT_ALIGNMENT_LEADING,
            true,
            None,
        );
        draw_text_aligned_ex(
            rt,
            dwrite,
            &fmt_total_or_remaining(pos, dur),
            bx + bw - pad - time_w,
            scrub_y - 8.0,
            time_w,
            16.0,
            &self.ui_font,
            11.5,
            500,
            time_col,
            DWRITE_TEXT_ALIGNMENT_TRAILING,
            true,
            None,
        );

        let track_x = bx + pad + time_w + 8.0;
        let track_w = (bw - pad * 2.0 - time_w * 2.0 - 16.0).max(80.0);
        let scrub_hit = D2D_RECT_F {
            left: track_x - 4.0,
            top: scrub_y - 10.0,
            right: track_x + track_w + 4.0,
            bottom: scrub_y + 14.0,
        };
        self.scrub_rect = scrub_hit;
        self.hit_rects.push(HitRect {
            rect: scrub_hit,
            id: HitId::MediaScrub,
        });

        let fill_col = D2D1_COLOR_F { a: accent.a * op1, ..accent };
        let empty_col = D2D1_COLOR_F {
            a: track_col.a * op1,
            ..track_col
        };

        let scrub_active = self.dragging_scrub || self.hover_hit == Some(HitId::MediaScrub);
        draw_music_bar(
            d2d,
            rt,
            &self.config.scrubber_style,
            track_x,
            scrub_y + 1.0,
            track_w,
            frac,
            self.waveform_phase,
            scrub_active,
            fill_col,
            empty_col,
        );

        // Tier 2: compact transport row
        let trans_y = 118.0 + dy2;
        let cx = bx + bw * 0.5;

        let prev_s = self.press_scale_for(HitId::MediaPrev);
        let prev_cx = cx - 62.0;
        let prev_r = D2D_RECT_F {
            left: prev_cx - 16.0,
            top: trans_y - 16.0,
            right: prev_cx + 16.0,
            bottom: trans_y + 16.0,
        };
        if self.hover_hit == Some(HitId::MediaPrev) {
            fill_circle(
                rt,
                prev_cx,
                trans_y,
                19.0 * prev_s,
                D2D1_COLOR_F { a: 0.12 * op2, ..fg },
            );
        }
        draw_prev_icon(d2d, rt, prev_cx, trans_y, D2D1_COLOR_F { a: op2, ..fg });
        self.hit_rects.push(HitRect {
            rect: prev_r,
            id: HitId::MediaPrev,
        });

        let play_s = self.press_scale_for(HitId::MediaPlayPause);
        let play_r = D2D_RECT_F {
            left: cx - 22.0,
            top: trans_y - 22.0,
            right: cx + 22.0,
            bottom: trans_y + 22.0,
        };
        let play_hover = self.hover_hit == Some(HitId::MediaPlayPause);
        if play_hover {
            fill_circle(rt, cx, trans_y, 19.0 * play_s, D2D1_COLOR_F { a: 0.12 * op2, ..fg });
        } else if is_glass {
            fill_circle(rt, cx, trans_y, 19.0 * play_s, D2D1_COLOR_F { a: 0.07 * op2, ..fg });
        }
        if is_playing {
            draw_pause_bars(
                rt,
                cx,
                trans_y,
                18.0 * play_s,
                D2D1_COLOR_F { a: op2, ..fg },
            );
        } else {
            draw_play_triangle(
                d2d,
                rt,
                cx + 1.5,
                trans_y,
                19.0 * play_s,
                D2D1_COLOR_F { a: op2, ..fg },
            );
        }
        self.hit_rects.push(HitRect {
            rect: play_r,
            id: HitId::MediaPlayPause,
        });

        let next_s = self.press_scale_for(HitId::MediaNext);
        let next_cx = cx + 62.0;
        let next_r = D2D_RECT_F {
            left: next_cx - 16.0,
            top: trans_y - 16.0,
            right: next_cx + 16.0,
            bottom: trans_y + 16.0,
        };
        if self.hover_hit == Some(HitId::MediaNext) {
            fill_circle(
                rt,
                next_cx,
                trans_y,
                19.0 * next_s,
                D2D1_COLOR_F { a: 0.12 * op2, ..fg },
            );
        }
        draw_next_icon(d2d, rt, next_cx, trans_y, D2D1_COLOR_F { a: op2, ..fg });
        self.hit_rects.push(HitRect {
            rect: next_r,
            id: HitId::MediaNext,
        });
    }

    pub(super) unsafe fn draw_controls_tab_v2(
        &mut self,
        d2d: &ID2D1Factory,
        rt: &ID2D1RenderTarget,
        dwrite: &IDWriteFactory,
        bx: f32,
        bw: f32,
        _bh: f32,
        fg: D2D1_COLOR_F,
        muted: D2D1_COLOR_F,
        _accent: D2D1_COLOR_F,
        subtle_pill: D2D1_COLOR_F,
        active_pill: D2D1_COLOR_F,
        active_text: D2D1_COLOR_F,
    ) {
        // Left: two tall bars (Brightness | Volume)
        let slider_h = 118.0;
        let slider_w = 40.0;
        let top = 20.0;
        let b_rect = D2D_RECT_F {
            left: bx + 20.0,
            top,
            right: bx + 20.0 + slider_w,
            bottom: top + slider_h,
        };
        self.bright_rect = b_rect;
        self.hit_rects.push(HitRect {
            rect: b_rect,
            id: HitId::BrightSlider,
        });
        draw_vertical_pill_slider(
            d2d,
            rt,
            b_rect,
            if self.brightness_supported {
                self.brightness_pct as f32 / 100.0
            } else {
                0.0
            },
            subtle_pill,
            fg,
            active_text,
            muted,
            false,
            false,
        );

        let v_rect = D2D_RECT_F {
            left: bx + 68.0,
            top,
            right: bx + 68.0 + slider_w,
            bottom: top + slider_h,
        };
        self.vol_rect = v_rect;
        self.hit_rects.push(HitRect {
            rect: v_rect,
            id: HitId::VolSlider,
        });
        let v_frac = if self.volume_muted { 0.0 } else { self.volume };
        draw_vertical_pill_slider(
            d2d,
            rt,
            v_rect,
            v_frac,
            subtle_pill,
            fg,
            active_text,
            muted,
            true,
            self.volume_muted,
        );

        // Right: four large toggles. A lit tile means on.
        let gx = bx + 120.0;
        let gw = bw - 140.0;
        let gap = 8.0;
        let tile_w = (gw - gap) / 2.0;
        let tile_h = (slider_h - gap) / 2.0;
        let tiles: [(&str, bool, HitId); 4] = [
            ("Wi-Fi", self.wifi_connected, HitId::TileWifi),
            ("Bluetooth", false, HitId::TileBluetooth),
            ("Focus", self.dnd_active, HitId::TileDnd),
            ("Night light", false, HitId::TileNightLight),
        ];

        for (idx, (title, active, hid)) in tiles.iter().enumerate() {
            let tx = gx + ((idx % 2) as f32) * (tile_w + gap);
            let ty = top + ((idx / 2) as f32) * (tile_h + gap);
            let (tile_bg, tile_fg) = if *active {
                (active_pill, active_text)
            } else {
                (subtle_pill, fg)
            };
            fill_squircle_rect(d2d, rt, tx, ty, tile_w, tile_h, 16.0, tile_bg);
            let (ix, iy) = (tx + 22.0, ty + tile_h * 0.5);
            match idx {
                0 => draw_wifi_icon(d2d, rt, ix, iy, 15.0, tile_fg),
                1 => draw_bluetooth_icon(d2d, rt, ix, iy, 15.0, tile_fg),
                2 => draw_moon_icon(d2d, rt, ix, iy, 15.0, tile_fg),
                _ => draw_sun_icon(d2d, rt, ix, iy, tile_fg),
            }
            draw_text_aligned(
                rt,
                dwrite,
                title,
                tx + 40.0,
                ty,
                tile_w - 46.0,
                tile_h,
                &self.ui_font,
                12.5,
                600,
                tile_fg,
                DWRITE_TEXT_ALIGNMENT_LEADING,
            );
            self.hit_rects.push(HitRect {
                rect: D2D_RECT_F {
                    left: tx,
                    top: ty,
                    right: tx + tile_w,
                    bottom: ty + tile_h,
                },
                id: *hid,
            });
        }
    }

    pub(super) unsafe fn draw_audio_tab_v2(
        &mut self,
        d2d: &ID2D1Factory,
        rt: &ID2D1RenderTarget,
        dwrite: &IDWriteFactory,
        bx: f32,
        bw: f32,
        _bh: f32,
        fg: D2D1_COLOR_F,
        muted: D2D1_COLOR_F,
        _accent: D2D1_COLOR_F,
        subtle_pill: D2D1_COLOR_F,
        _active_pill: D2D1_COLOR_F,
        _active_text: D2D1_COLOR_F,
    ) {
        // Left: compact mic status/timer badge OR live Camera Mirror preview (y 42..142)
        let lx = bx + 20.0;
        let lw = 112.0;
        fill_squircle_rect(d2d, rt, lx, 42.0, lw, 100.0, 16.0, subtle_pill);

        if self.camera_mirror_active {
            let cam_r = D2D_RECT_F {
                left: lx + 6.0,
                top: 46.0,
                right: lx + lw - 6.0,
                bottom: 110.0,
            };
            if let Some(ref frame) = self.camera_frame {
                draw_bgra_thumb_rounded(d2d, rt, frame, cam_r, 11.0);
                fill_rounded_rect(
                    rt,
                    cam_r.left + 4.0,
                    cam_r.top + 4.0,
                    42.0,
                    13.0,
                    6.5,
                    hex_color("#000000", 0.62),
                );
                draw_text_aligned(
                    rt,
                    dwrite,
                    "MIRROR",
                    cam_r.left + 4.0,
                    cam_r.top + 4.0,
                    42.0,
                    13.0,
                    &self.mono_font,
                    7.5,
                    700,
                    hex_color("#22C55E", 1.0),
                    DWRITE_TEXT_ALIGNMENT_CENTER,
                );
            } else {
                let st = if self.camera_status.is_empty() {
                    "Starting camera..."
                } else {
                    self.camera_status.as_str()
                };
                draw_text_aligned(
                    rt,
                    dwrite,
                    st,
                    cam_r.left + 4.0,
                    cam_r.top + 18.0,
                    lw - 20.0,
                    28.0,
                    &self.ui_font,
                    9.5,
                    500,
                    muted,
                    DWRITE_TEXT_ALIGNMENT_CENTER,
                );
            }
            self.hit_rects.push(HitRect {
                rect: cam_r,
                id: HitId::AudioCameraMirror,
            });
        } else {
            let call_lbl = if self.call_active {
                format!("{:02}:{:02}", self.call_seconds / 60, self.call_seconds % 60)
            } else {
                "IDLE".to_string()
            };
            draw_text_aligned(
                rt,
                dwrite,
                &call_lbl,
                lx + 8.0,
                46.0,
                lw - 16.0,
                14.0,
                &self.mono_font,
                9.5,
                600,
                if self.call_active {
                    hex_color("#22C55E", 1.0)
                } else {
                    muted
                },
                DWRITE_TEXT_ALIGNMENT_CENTER,
            );

            let mic_s = self.press_scale_for(HitId::QuickMicMute);
            let mic_cx = lx + lw * 0.5;
            let mic_cy = 84.0;
            let mic_r = 22.0 * mic_s;
            let mic_col = if self.mic_muted {
                hex_color("#EF4444", 1.0)
            } else {
                hex_color("#22C55E", 1.0)
            };
            fill_circle(rt, mic_cx, mic_cy, mic_r, D2D1_COLOR_F { a: 0.18, ..mic_col });
            stroke_circle(rt, mic_cx, mic_cy, mic_r, 1.4, mic_col);
            draw_mic_icon(d2d, rt, mic_cx, mic_cy - 3.0, 14.0 * mic_s, self.mic_muted, mic_col);
            draw_text_aligned(
                rt,
                dwrite,
                if self.mic_muted { "MUTED" } else { "LIVE" },
                mic_cx - 28.0,
                mic_cy + 7.0,
                56.0,
                12.0,
                &self.mono_font,
                8.0,
                700,
                mic_col,
                DWRITE_TEXT_ALIGNMENT_CENTER,
            );
            self.hit_rects.push(HitRect {
                rect: D2D_RECT_F {
                    left: mic_cx - 24.0,
                    top: mic_cy - 24.0,
                    right: mic_cx + 24.0,
                    bottom: mic_cy + 24.0,
                },
                id: HitId::QuickMicMute,
            });
        }

        let test_r = D2D_RECT_F {
            left: lx + 10.0,
            top: 114.0,
            right: lx + lw - 10.0,
            bottom: 134.0,
        };
        fill_rounded_rect(
            rt,
            test_r.left,
            test_r.top,
            lw - 20.0,
            20.0,
            10.0,
            D2D1_COLOR_F { a: 0.10, ..fg },
        );
        draw_text_aligned(
            rt,
            dwrite,
            "Test Chime",
            test_r.left,
            test_r.top,
            lw - 20.0,
            20.0,
            &self.ui_font,
            10.0,
            500,
            fg,
            DWRITE_TEXT_ALIGNMENT_CENTER,
        );
        self.hit_rects.push(HitRect {
            rect: test_r,
            id: HitId::AudioTestChime,
        });

        // Right: compact stacked Output pills + Input pills
        let rx = lx + lw + 12.0;
        let rw = bw - (rx - bx) - 22.0;
        draw_text_aligned(
            rt,
            dwrite,
            "OUTPUT",
            rx,
            42.0,
            (rw - 126.0).max(40.0),
            12.0,
            &self.mono_font,
            8.5,
            600,
            muted,
            DWRITE_TEXT_ALIGNMENT_LEADING,
        );
        let cam_r = D2D_RECT_F {
            left: rx + rw - 118.0,
            top: 40.0,
            right: rx + rw - 64.0,
            bottom: 58.0,
        };
        fill_rounded_rect(
            rt,
            cam_r.left,
            cam_r.top,
            54.0,
            18.0,
            9.0,
            if self.camera_mirror_active {
                D2D1_COLOR_F { a: 0.22, ..hex_color("#22C55E", 1.0) }
            } else {
                D2D1_COLOR_F { a: 0.08, ..fg }
            },
        );
        draw_text_aligned(
            rt,
            dwrite,
            if self.camera_mirror_active { "Cam ON" } else { "Mirror" },
            cam_r.left,
            cam_r.top,
            54.0,
            18.0,
            &self.ui_font,
            8.5,
            if self.camera_mirror_active { 600 } else { 500 },
            if self.camera_mirror_active {
                hex_color("#22C55E", 1.0)
            } else if self.has_camera {
                fg
            } else {
                muted
            },
            DWRITE_TEXT_ALIGNMENT_CENTER,
        );
        self.hit_rects.push(HitRect {
            rect: cam_r,
            id: HitId::AudioCameraMirror,
        });

        let snd_r = D2D_RECT_F {
            left: rx + rw - 60.0,
            top: 40.0,
            right: rx + rw,
            bottom: 58.0,
        };
        fill_rounded_rect(
            rt,
            snd_r.left,
            snd_r.top,
            60.0,
            18.0,
            9.0,
            D2D1_COLOR_F { a: 0.08, ..fg },
        );
        draw_text_aligned(
            rt,
            dwrite,
            "Sound ↗",
            snd_r.left,
            snd_r.top,
            60.0,
            18.0,
            &self.ui_font,
            8.5,
            400,
            muted,
            DWRITE_TEXT_ALIGNMENT_CENTER,
        );
        self.hit_rects.push(HitRect {
            rect: snd_r,
            id: HitId::AudioOpenSound,
        });

        let mut ry = 56.0;
        for (idx, dev) in self.render_devices.iter().take(2).enumerate() {
            let dr = D2D_RECT_F {
                left: rx,
                top: ry,
                right: rx + rw,
                bottom: ry + 20.0,
            };
            fill_rounded_rect(
                rt,
                dr.left,
                dr.top,
                rw,
                20.0,
                9.0,
                if dev.is_default {
                    D2D1_COLOR_F { a: 0.16, ..fg }
                } else {
                    subtle_pill
                },
            );
            fill_circle(
                rt,
                dr.left + 11.0,
                dr.top + 10.0,
                2.8,
                if dev.is_default {
                    hex_color("#22C55E", 1.0)
                } else {
                    D2D1_COLOR_F { a: 0.25, ..muted }
                },
            );
            draw_text_aligned(
                rt,
                dwrite,
                &dev.name,
                dr.left + 20.0,
                dr.top,
                rw - 28.0,
                20.0,
                &self.ui_font,
                10.0,
                if dev.is_default { 600 } else { 400 },
                fg,
                DWRITE_TEXT_ALIGNMENT_LEADING,
            );
            self.hit_rects.push(HitRect {
                rect: dr,
                id: HitId::AudioPickRender(idx),
            });
            ry += 23.0;
        }

        draw_text_aligned(
            rt,
            dwrite,
            "INPUT",
            rx,
            101.0,
            rw,
            12.0,
            &self.mono_font,
            8.5,
            600,
            muted,
            DWRITE_TEXT_ALIGNMENT_LEADING,
        );
        let cap_count = self.capture_devices.len().min(2).max(1);
        let cap_gap = 6.0;
        let cap_w = (rw - cap_gap * (cap_count as f32 - 1.0)) / (cap_count as f32);
        for (idx, dev) in self.capture_devices.iter().take(2).enumerate() {
            let cx = rx + (idx as f32) * (cap_w + cap_gap);
            let dr = D2D_RECT_F {
                left: cx,
                top: 116.0,
                right: cx + cap_w,
                bottom: 138.0,
            };
            fill_rounded_rect(
                rt,
                dr.left,
                dr.top,
                cap_w,
                22.0,
                10.0,
                if dev.is_default {
                    D2D1_COLOR_F { a: 0.16, ..fg }
                } else {
                    subtle_pill
                },
            );
            fill_circle(
                rt,
                dr.left + 10.0,
                dr.top + 11.0,
                2.8,
                if dev.is_default {
                    hex_color("#22C55E", 1.0)
                } else {
                    D2D1_COLOR_F { a: 0.25, ..muted }
                },
            );
            draw_text_aligned(
                rt,
                dwrite,
                &dev.name,
                dr.left + 18.0,
                dr.top,
                cap_w - 24.0,
                22.0,
                &self.ui_font,
                9.5,
                if dev.is_default { 600 } else { 400 },
                fg,
                DWRITE_TEXT_ALIGNMENT_LEADING,
            );
            self.hit_rects.push(HitRect {
                rect: dr,
                id: HitId::AudioPickCapture(idx),
            });
        }
        if self.capture_devices.is_empty() {
            draw_text_aligned(
                rt,
                dwrite,
                "No input device",
                rx,
                116.0,
                rw,
                22.0,
                &self.ui_font,
                10.0,
                400,
                muted,
                DWRITE_TEXT_ALIGNMENT_CENTER,
            );
        }
    }

    pub(super) unsafe fn draw_capture_tab_v2(
        &mut self,
        d2d: &ID2D1Factory,
        rt: &ID2D1RenderTarget,
        dwrite: &IDWriteFactory,
        bx: f32,
        bw: f32,
        _bh: f32,
        fg: D2D1_COLOR_F,
        muted: D2D1_COLOR_F,
        _accent: D2D1_COLOR_F,
        subtle_pill: D2D1_COLOR_F,
    ) {
        // Top row: Shot | Snip | Record pills (y 42..82)
        let gap = 8.0;
        let card_w = (bw - 40.0 - gap * 2.0) / 3.0;
        let rec_lbl = if self.capture_recording {
            format!("{:02}:{:02}", self.capture_rec_seconds / 60, self.capture_rec_seconds % 60)
        } else {
            "Record MP4".to_string()
        };
        let actions = [
            ("Shot", "Clipboard", false, HitId::CaptureScreenshot),
            ("Snip", "Region", false, HitId::CaptureSnip),
            (
                if self.capture_recording { "Stop" } else { "Record" },
                &rec_lbl,
                self.capture_recording,
                HitId::CaptureRecordToggle,
            ),
        ];
        for (idx, (title, sub, active, hid)) in actions.iter().enumerate() {
            let cx = bx + 20.0 + (idx as f32) * (card_w + gap);
            let r = D2D_RECT_F {
                left: cx,
                top: 42.0,
                right: cx + card_w,
                bottom: 82.0,
            };
            let bg_c = if *active {
                hex_color("#EF4444", 0.24)
            } else {
                subtle_pill
            };
            fill_squircle_rect(d2d, rt, r.left, r.top, card_w, 40.0, 13.0, bg_c);
            draw_text_aligned(
                rt,
                dwrite,
                title,
                r.left + 6.0,
                r.top + 4.0,
                card_w - 12.0,
                17.0,
                &self.ui_font,
                12.0,
                600,
                if *active { hex_color("#FCA5A5", 1.0) } else { fg },
                DWRITE_TEXT_ALIGNMENT_CENTER,
            );
            draw_text_aligned(
                rt,
                dwrite,
                sub,
                r.left + 6.0,
                r.top + 20.0,
                card_w - 12.0,
                14.0,
                &self.mono_font,
                9.0,
                400,
                muted,
                DWRITE_TEXT_ALIGNMENT_CENTER,
            );
            self.hit_rects.push(HitRect { rect: r, id: *hid });
        }

        draw_text_aligned(
            rt,
            dwrite,
            "QUICK APPS",
            bx + 20.0,
            89.0,
            bw - 40.0,
            12.0,
            &self.mono_font,
            8.5,
            600,
            muted,
            DWRITE_TEXT_ALIGNMENT_LEADING,
        );

        // Single compact 4-slot Quick Apps row (y 104..140)
        let qgap = 6.0;
        let app_w = (bw - 40.0 - qgap * 3.0) / 4.0;
        let app_h = 36.0;
        for slot in 0..4usize {
            let ax = bx + 20.0 + (slot as f32) * (app_w + qgap);
            let ay = 104.0;
            let r = D2D_RECT_F {
                left: ax,
                top: ay,
                right: ax + app_w,
                bottom: ay + app_h,
            };
            fill_squircle_rect(d2d, rt, ax, ay, app_w, app_h, 11.0, subtle_pill);
            if let Some(app) = self.config.quick_apps.get(slot).filter(|a| !a.exe_path.is_empty()) {
                if let Some(icon) = self.quick_app_icons.get(&app.exe_path) {
                    draw_bgra_thumb_rounded(
                        d2d,
                        rt,
                        icon,
                        D2D_RECT_F {
                            left: ax + 7.0,
                            top: ay + 8.0,
                            right: ax + 27.0,
                            bottom: ay + 28.0,
                        },
                        5.0,
                    );
                } else {
                    fill_rounded_rect(
                        rt,
                        ax + 7.0,
                        ay + 8.0,
                        20.0,
                        20.0,
                        5.0,
                        D2D1_COLOR_F { a: 0.14, ..fg },
                    );
                }
                draw_text_aligned(
                    rt,
                    dwrite,
                    &app.name,
                    ax + 31.0,
                    ay,
                    app_w - 35.0,
                    app_h,
                    &self.ui_font,
                    10.0,
                    500,
                    fg,
                    DWRITE_TEXT_ALIGNMENT_LEADING,
                );
                self.hit_rects.push(HitRect {
                    rect: r,
                    id: HitId::QuickAppLaunch(slot),
                });
            } else {
                draw_text_aligned(
                    rt,
                    dwrite,
                    "+ Slot",
                    ax + 4.0,
                    ay,
                    app_w - 8.0,
                    app_h,
                    &self.mono_font,
                    9.0,
                    400,
                    D2D1_COLOR_F { a: 0.5, ..muted },
                    DWRITE_TEXT_ALIGNMENT_CENTER,
                );
                self.hit_rects.push(HitRect {
                    rect: r,
                    id: HitId::TileStudio,
                });
            }
        }
    }

    pub(super) unsafe fn draw_bento_tab_v2(
        &mut self,
        d2d: &ID2D1Factory,
        rt: &ID2D1RenderTarget,
        dwrite: &IDWriteFactory,
        bx: f32,
        bw: f32,
        bh: f32,
        fg: D2D1_COLOR_F,
        muted: D2D1_COLOR_F,
        accent: D2D1_COLOR_F,
        subtle_pill: D2D1_COLOR_F,
        active_pill: D2D1_COLOR_F,
        active_text: D2D1_COLOR_F,
    ) {
        if self.bento_focus_mode {
            let back_r = D2D_RECT_F {
                left: bx + bw - 88.0,
                top: 8.0,
                right: bx + bw - 20.0,
                bottom: 28.0,
            };
            fill_rounded_rect(rt, back_r.left, back_r.top, 66.0, 20.0, 10.0, subtle_pill);
            draw_text_aligned(
                rt,
                dwrite,
                "← Back",
                back_r.left,
                back_r.top,
                66.0,
                20.0,
                &self.ui_font,
                10.0,
                600,
                fg,
                DWRITE_TEXT_ALIGNMENT_CENTER,
            );
            self.hit_rects.push(HitRect {
                rect: back_r,
                id: HitId::BentoBellFocus,
            });
            self.draw_focus_tab(
                d2d,
                rt,
                dwrite,
                bx,
                bw,
                bh,
                fg,
                muted,
                accent,
                subtle_pill,
                active_pill,
                active_text,
            );
            return;
        }

        // One or two large cards, each with a single headline and one quiet line.
        let kinds: Vec<String> = if self.config.bento_cards.is_empty() {
            DEFAULT_BENTO_CARDS.map(String::from).to_vec()
        } else {
            self.config.bento_cards.iter().take(2).cloned().collect()
        };
        let gap = 8.0;
        let n = kinds.len() as f32;
        let card_w = (bw - 40.0 - gap * (n - 1.0)) / n;
        let card_h = 118.0;
        let cy = 20.0;

        for (slot, kind) in kinds.iter().enumerate() {
            let cx = bx + 20.0 + (slot as f32) * (card_w + gap);
            fill_squircle_rect(d2d, rt, cx, cy, card_w, card_h, 18.0, subtle_pill);
            self.hit_rects.push(HitRect {
                rect: D2D_RECT_F {
                    left: cx,
                    top: cy,
                    right: cx + card_w,
                    bottom: cy + card_h,
                },
                id: HitId::BentoCard(slot),
            });

            // (headline, headline size, quiet line, quiet line color)
            let (headline, size, sub, sub_col) = match kind.as_str() {
                "todo" => {
                    let open = self.config.todo_items.iter().filter(|t| !t.done).count();
                    if open == 0 {
                        ("All done".to_string(), 18.0, "To-do".to_string(), muted)
                    } else {
                        self.draw_bento_todos(rt, dwrite, cx, cy, card_w, card_h, fg, muted);
                        continue;
                    }
                }
                "weather" => (
                    self.bento_weather_temp.clone(),
                    30.0,
                    self.bento_weather_sub.clone(),
                    muted,
                ),
                "pc_stats" => {
                    // "CPU 12% · 8200 MB" reads better as a headline and a line under it.
                    let mut parts = self.bento_pc_stats.splitn(2, " · ");
                    let cpu = parts.next().unwrap_or_default().to_string();
                    let ram = parts.next().unwrap_or_default().to_string();
                    (cpu, 22.0, ram, muted)
                }
                "focus_timer" => (
                    format!(
                        "{:02}:{:02}",
                        self.focus.remaining_sec / 60,
                        self.focus.remaining_sec % 60
                    ),
                    30.0,
                    if self.focus.pomodoro_running {
                        "Focusing".to_string()
                    } else {
                        "Focus timer".to_string()
                    },
                    muted,
                ),
                "calendar" => match self.calendar_next {
                    Some(ref ev) => {
                        let when_col = if ev.is_live {
                            hex_color("#22C55E", 1.0)
                        } else {
                            muted
                        };
                        (ev.title.clone(), 17.0, ev.countdown_label.clone(), when_col)
                    }
                    None => ("Nothing next".to_string(), 17.0, "Calendar".to_string(), muted),
                },
                "battery" => {
                    if self.has_battery {
                        let state = if self.ac_online { "Charging" } else { "Battery" };
                        (
                            format!("{}%", self.battery_pct),
                            30.0,
                            state.to_string(),
                            muted,
                        )
                    } else {
                        ("Plugged in".to_string(), 18.0, "No battery".to_string(), muted)
                    }
                }
                _ => {
                    let lt = GetLocalTime();
                    (
                        format!("{:02}:{:02}", lt.wHour, lt.wMinute),
                        30.0,
                        self.bento_worldclock.clone(),
                        muted,
                    )
                }
            };

            draw_text_aligned_ex(
                rt,
                dwrite,
                &headline,
                cx + 16.0,
                cy + 28.0,
                card_w - 32.0,
                40.0,
                &self.ui_font,
                size,
                600,
                fg,
                DWRITE_TEXT_ALIGNMENT_LEADING,
                true,
                Some(-0.015),
            );
            draw_text_aligned(
                rt,
                dwrite,
                &sub,
                cx + 16.0,
                cy + 68.0,
                card_w - 32.0,
                18.0,
                &self.ui_font,
                12.0,
                400,
                sub_col,
                DWRITE_TEXT_ALIGNMENT_LEADING,
            );

            let can_join = kind == "calendar"
                && self
                    .calendar_next
                    .as_ref()
                    .is_some_and(|ev| !ev.meeting_url.is_empty());
            if can_join {
                let jr = D2D_RECT_F {
                    left: cx + card_w - 62.0,
                    top: cy + card_h - 36.0,
                    right: cx + card_w - 12.0,
                    bottom: cy + card_h - 12.0,
                };
                fill_rounded_rect(rt, jr.left, jr.top, 50.0, 24.0, 12.0, active_pill);
                draw_text_aligned(
                    rt,
                    dwrite,
                    "Join",
                    jr.left,
                    jr.top,
                    50.0,
                    24.0,
                    &self.ui_font,
                    11.5,
                    600,
                    active_text,
                    DWRITE_TEXT_ALIGNMENT_CENTER,
                );
                self.hit_rects.push(HitRect {
                    rect: jr,
                    id: HitId::CalendarJoin,
                });
            }
        }
    }

    /// Up to three open to-dos, centered in their card. Click one to tick it off.
    #[allow(clippy::too_many_arguments)]
    unsafe fn draw_bento_todos(
        &mut self,
        rt: &ID2D1RenderTarget,
        dwrite: &IDWriteFactory,
        cx: f32,
        cy: f32,
        card_w: f32,
        card_h: f32,
        fg: D2D1_COLOR_F,
        muted: D2D1_COLOR_F,
    ) {
        let open: Vec<(u64, String)> = self
            .config
            .todo_items
            .iter()
            .filter(|t| !t.done)
            .take(3)
            .map(|t| (t.id, t.text.clone()))
            .collect();
        let row_h = 28.0;
        let mut ty = cy + (card_h - row_h * open.len() as f32) * 0.5;
        for (id, text) in open {
            stroke_circle(rt, cx + 23.0, ty + row_h * 0.5, 6.0, 1.4, muted);
            draw_text_aligned(
                rt,
                dwrite,
                &text,
                cx + 38.0,
                ty,
                card_w - 50.0,
                row_h,
                &self.ui_font,
                12.5,
                500,
                fg,
                DWRITE_TEXT_ALIGNMENT_LEADING,
            );
            self.hit_rects.push(HitRect {
                rect: D2D_RECT_F {
                    left: cx + 10.0,
                    top: ty,
                    right: cx + card_w - 10.0,
                    bottom: ty + row_h,
                },
                id: HitId::BentoTodoToggle(id),
            });
            ty += row_h;
        }
    }

    pub(super) unsafe fn draw_shelf_tab_v2(
        &mut self,
        d2d: &ID2D1Factory,
        rt: &ID2D1RenderTarget,
        dwrite: &IDWriteFactory,
        bx: f32,
        bw: f32,
        _bh: f32,
        fg: D2D1_COLOR_F,
        muted: D2D1_COLOR_F,
        accent: D2D1_COLOR_F,
        subtle_pill: D2D1_COLOR_F,
        active_pill: D2D1_COLOR_F,
        active_text: D2D1_COLOR_F,
    ) {
        if self.shelf_items.is_empty() {
            draw_text_aligned(
                rt,
                dwrite,
                "Drop files here to keep them handy",
                bx + 34.0,
                20.0,
                bw - 68.0,
                118.0,
                &self.ui_font,
                13.0,
                400,
                muted,
                DWRITE_TEXT_ALIGNMENT_CENTER,
            );
            return;
        }

        draw_text_aligned(
            rt,
            dwrite,
            &match self.shelf_items.len() {
                1 => "1 file".to_string(),
                n => format!("{n} files"),
            },
            bx + 20.0,
            18.0,
            bw - 180.0,
            20.0,
            &self.ui_font,
            12.5,
            600,
            fg,
            DWRITE_TEXT_ALIGNMENT_LEADING,
        );

        let send_r = D2D_RECT_F {
            left: bx + bw - 130.0,
            top: 18.0,
            right: bx + bw - 66.0,
            bottom: 38.0,
        };
        fill_rounded_rect(rt, send_r.left, send_r.top, 64.0, 20.0, 10.0, active_pill);
        draw_text_aligned(
            rt,
            dwrite,
            "To phone",
            send_r.left,
            send_r.top,
            64.0,
            20.0,
            &self.ui_font,
            10.0,
            600,
            active_text,
            DWRITE_TEXT_ALIGNMENT_CENTER,
        );
        self.hit_rects.push(HitRect {
            rect: send_r,
            id: HitId::ShelfSendPhone,
        });

        let clear_r = D2D_RECT_F {
            left: bx + bw - 60.0,
            top: 18.0,
            right: bx + bw - 20.0,
            bottom: 38.0,
        };
        fill_rounded_rect(rt, clear_r.left, clear_r.top, 38.0, 20.0, 10.0, subtle_pill);
        draw_text_aligned(
            rt,
            dwrite,
            "Clear",
            clear_r.left,
            clear_r.top,
            38.0,
            20.0,
            &self.ui_font,
            10.0,
            500,
            muted,
            DWRITE_TEXT_ALIGNMENT_CENTER,
        );
        self.hit_rects.push(HitRect {
            rect: clear_r,
            id: HitId::ShelfClear,
        });

        let max_scroll = self.shelf_items.len().saturating_sub(3);
        if self.shelf_scroll > max_scroll {
            self.shelf_scroll = max_scroll;
        }

        let gap = 6.0;
        let pill_w = (bw - 40.0 - gap * 2.0) / 3.0;
        let pill_h = 84.0;
        let visible: Vec<ShelfItem> = self
            .shelf_items
            .iter()
            .skip(self.shelf_scroll)
            .take(3)
            .cloned()
            .collect();

        for (i, item) in visible.iter().enumerate() {
            let px = bx + 20.0 + (i as f32) * (pill_w + gap);
            let py = 52.0;
            fill_squircle_rect(d2d, rt, px, py, pill_w, pill_h, 14.0, subtle_pill);
            let card_r = D2D_RECT_F {
                left: px,
                top: py,
                right: px + pill_w,
                bottom: py + pill_h,
            };
            self.hit_rects.push(HitRect {
                rect: card_r,
                id: HitId::ShelfOpen(item.id),
            });
            self.hit_rects.push(HitRect {
                rect: card_r,
                id: HitId::ShelfRow(item.id),
            });

            let thumb_r = D2D_RECT_F {
                left: px + 8.0,
                top: py + 8.0,
                right: px + 38.0,
                bottom: py + 38.0,
            };
            if let Some(th) = self.shelf_thumbs.get(&item.id) {
                draw_bgra_thumb_rounded(d2d, rt, th, thumb_r, 7.0);
            } else {
                fill_rounded_rect(
                    rt,
                    thumb_r.left,
                    thumb_r.top,
                    30.0,
                    30.0,
                    7.0,
                    D2D1_COLOR_F { a: 0.16, ..accent },
                );
                let ext_tag = if item.ext.is_empty() {
                    "DIR".to_string()
                } else {
                    item.ext
                        .chars()
                        .take(4)
                        .collect::<String>()
                        .to_ascii_uppercase()
                };
                draw_text_aligned(
                    rt,
                    dwrite,
                    &ext_tag,
                    thumb_r.left,
                    thumb_r.top,
                    30.0,
                    30.0,
                    &self.mono_font,
                    7.5,
                    700,
                    fg,
                    DWRITE_TEXT_ALIGNMENT_CENTER,
                );
            }

            draw_text_aligned(
                rt,
                dwrite,
                &item.name,
                px + 8.0,
                py + 40.0,
                pill_w - 32.0,
                16.0,
                &self.ui_font,
                10.0,
                500,
                fg,
                DWRITE_TEXT_ALIGNMENT_LEADING,
            );
            let kb = (item.size_bytes as f64 / 1024.0).max(0.1);
            let sz_lbl = if kb >= 1024.0 {
                format!("{:.1} MB", kb / 1024.0)
            } else {
                format!("{:.0} KB", kb)
            };
            draw_text_aligned(
                rt,
                dwrite,
                &sz_lbl,
                px + 8.0,
                py + 55.0,
                pill_w - 32.0,
                12.0,
                &self.mono_font,
                8.0,
                400,
                muted,
                DWRITE_TEXT_ALIGNMENT_LEADING,
            );

            let rem_r = D2D_RECT_F {
                left: px + pill_w - 26.0,
                top: py + 6.0,
                right: px + pill_w - 6.0,
                bottom: py + 26.0,
            };
            fill_circle(rt, rem_r.left + 10.0, rem_r.top + 10.0, 9.0, D2D1_COLOR_F { a: 0.10, ..fg });
            draw_text_aligned(
                rt,
                dwrite,
                "×",
                rem_r.left,
                rem_r.top,
                20.0,
                20.0,
                &self.mono_font,
                9.5,
                600,
                muted,
                DWRITE_TEXT_ALIGNMENT_CENTER,
            );
            self.hit_rects.push(HitRect {
                rect: rem_r,
                id: HitId::ShelfRemove(item.id),
            });
        }
    }

    pub(super) unsafe fn draw_clipboard_tab_v2(
        &mut self,
        d2d: &ID2D1Factory,
        rt: &ID2D1RenderTarget,
        dwrite: &IDWriteFactory,
        bx: f32,
        bw: f32,
        _bh: f32,
        fg: D2D1_COLOR_F,
        muted: D2D1_COLOR_F,
        accent: D2D1_COLOR_F,
        subtle_pill: D2D1_COLOR_F,
        active_pill: D2D1_COLOR_F,
        active_text: D2D1_COLOR_F,
    ) {
        let filters = [("all", "ALL", 34.0), ("text", "TEXT", 38.0), ("links", "LINKS", 44.0), ("images", "IMG", 36.0), ("files", "FILE", 36.0)];
        let mut fx = bx + 20.0;
        for (idx, (f, lbl, fw)) in filters.iter().enumerate() {
            let r = D2D_RECT_F {
                left: fx,
                top: 42.0,
                right: fx + fw,
                bottom: 62.0,
            };
            let sel = self.clipboard_filter == *f;
            fill_rounded_rect(
                rt,
                r.left,
                r.top,
                *fw,
                20.0,
                10.0,
                if sel { active_pill } else { subtle_pill },
            );
            draw_text_aligned(
                rt,
                dwrite,
                lbl,
                r.left,
                r.top,
                *fw,
                20.0,
                &self.mono_font,
                8.0,
                600,
                if sel { active_text } else { muted },
                DWRITE_TEXT_ALIGNMENT_CENTER,
            );
            self.hit_rects.push(HitRect {
                rect: r,
                id: HitId::ClipFilter(idx),
            });
            fx += fw + 4.0;
        }

        let clear_r = D2D_RECT_F {
            left: bx + bw - 66.0,
            top: 42.0,
            right: bx + bw - 20.0,
            bottom: 62.0,
        };
        fill_rounded_rect(rt, clear_r.left, clear_r.top, 44.0, 20.0, 10.0, subtle_pill);
        draw_text_aligned(
            rt,
            dwrite,
            "Clear",
            clear_r.left,
            clear_r.top,
            44.0,
            20.0,
            &self.ui_font,
            9.5,
            500,
            muted,
            DWRITE_TEXT_ALIGNMENT_CENTER,
        );
        self.hit_rects.push(HitRect {
            rect: clear_r,
            id: HitId::ClipClear,
        });

        let filter = self.clipboard_filter.as_str();
        let filtered: Vec<ClipboardItemView> = self
            .clipboard_items
            .iter()
            .filter(|i| filter == "all" || i.kind == filter)
            .cloned()
            .collect();

        if filtered.is_empty() {
            draw_text_aligned(
                rt,
                dwrite,
                "Clipboard empty · sensitive passwords skipped",
                bx + 20.0,
                68.0,
                bw - 40.0,
                72.0,
                &self.ui_font,
                11.5,
                400,
                muted,
                DWRITE_TEXT_ALIGNMENT_CENTER,
            );
            return;
        }

        let max_scroll = filtered.len().saturating_sub(2);
        if self.clipboard_scroll > max_scroll {
            self.clipboard_scroll = max_scroll;
        }

        let row_h = 34.0;
        for (i, item) in filtered
            .iter()
            .skip(self.clipboard_scroll)
            .take(2)
            .enumerate()
        {
            let ry = 68.0 + (i as f32) * (row_h + 4.0);
            let row_w = bw - 40.0;
            fill_squircle_rect(d2d, rt, bx + 20.0, ry, row_w, row_h, 12.0, subtle_pill);
            let row_r = D2D_RECT_F {
                left: bx + 20.0,
                top: ry,
                right: bx + 20.0 + row_w - 58.0,
                bottom: ry + row_h,
            };
            self.hit_rects.push(HitRect {
                rect: row_r,
                id: HitId::ClipRow(item.id),
            });

            let mut text_x = bx + 28.0;
            if item.kind == "images" {
                if let Some(th) = self.clipboard_thumbs.get(&item.id) {
                    draw_bgra_thumb_rounded(
                        d2d,
                        rt,
                        th,
                        D2D_RECT_F {
                            left: text_x,
                            top: ry + 4.0,
                            right: text_x + 26.0,
                            bottom: ry + 30.0,
                        },
                        5.0,
                    );
                    text_x += 30.0;
                }
            } else {
                let (tag, col) = match item.kind.as_str() {
                    "links" => ("URL", hex_color("#38BDF8", 1.0)),
                    "files" => ("FILE", hex_color("#F59E0B", 1.0)),
                    "snippets" => ("SNIP", hex_color("#A855F7", 1.0)),
                    _ => ("TXT", accent),
                };
                fill_rounded_rect(
                    rt,
                    text_x,
                    ry + 9.0,
                    26.0,
                    16.0,
                    6.0,
                    D2D1_COLOR_F { a: 0.16, ..col },
                );
                draw_text_aligned(
                    rt,
                    dwrite,
                    tag,
                    text_x,
                    ry + 9.0,
                    26.0,
                    16.0,
                    &self.mono_font,
                    7.0,
                    700,
                    col,
                    DWRITE_TEXT_ALIGNMENT_CENTER,
                );
                text_x += 30.0;
            }

            draw_text_aligned(
                rt,
                dwrite,
                &item.preview,
                text_x,
                ry + 3.0,
                row_w - (text_x - bx) - 46.0,
                15.0,
                &self.ui_font,
                10.5,
                500,
                fg,
                DWRITE_TEXT_ALIGNMENT_LEADING,
            );
            draw_text_aligned(
                rt,
                dwrite,
                &item.title,
                text_x,
                ry + 17.0,
                row_w - (text_x - bx) - 46.0,
                13.0,
                &self.mono_font,
                8.0,
                400,
                muted,
                DWRITE_TEXT_ALIGNMENT_LEADING,
            );

            let pin_r = D2D_RECT_F {
                left: bx + 20.0 + row_w - 56.0,
                top: ry + 7.0,
                right: bx + 20.0 + row_w - 30.0,
                bottom: ry + 27.0,
            };
            fill_rounded_rect(
                rt,
                pin_r.left,
                pin_r.top,
                26.0,
                20.0,
                10.0,
                if item.pinned {
                    active_pill
                } else {
                    D2D1_COLOR_F { a: 0.10, ..fg }
                },
            );
            draw_text_aligned(
                rt,
                dwrite,
                if item.pinned { "PIN" } else { "·" },
                pin_r.left,
                pin_r.top,
                26.0,
                20.0,
                &self.mono_font,
                8.0,
                600,
                if item.pinned { active_text } else { muted },
                DWRITE_TEXT_ALIGNMENT_CENTER,
            );
            self.hit_rects.push(HitRect {
                rect: pin_r,
                id: HitId::ClipPin(item.id, !item.pinned),
            });

            let del_r = D2D_RECT_F {
                left: bx + 20.0 + row_w - 24.0,
                top: ry + 7.0,
                right: bx + 20.0 + row_w - 4.0,
                bottom: ry + 27.0,
            };
            fill_circle(rt, del_r.left + 10.0, del_r.top + 10.0, 9.0, D2D1_COLOR_F { a: 0.08, ..fg });
            draw_text_aligned(
                rt,
                dwrite,
                "×",
                del_r.left,
                del_r.top,
                20.0,
                20.0,
                &self.mono_font,
                9.0,
                600,
                muted,
                DWRITE_TEXT_ALIGNMENT_CENTER,
            );
            self.hit_rects.push(HitRect {
                rect: del_r,
                id: HitId::ClipDelete(item.id),
            });
        }
    }

    pub(super) unsafe fn draw_web_tab_v2(
        &mut self,
        d2d: &ID2D1Factory,
        rt: &ID2D1RenderTarget,
        dwrite: &IDWriteFactory,
        bx: f32,
        bw: f32,
        bh: f32,
        fg: D2D1_COLOR_F,
        muted: D2D1_COLOR_F,
        accent: D2D1_COLOR_F,
        subtle_pill: D2D1_COLOR_F,
        active_pill: D2D1_COLOR_F,
        active_text: D2D1_COLOR_F,
    ) {
        let sub_tabs = [(0u8, "Web Apps"), (1u8, "Drop Beam")];
        let mut sx = bx + 20.0;
        for (idx, lbl) in sub_tabs {
            let sw = 78.0;
            let r = D2D_RECT_F {
                left: sx,
                top: 42.0,
                right: sx + sw,
                bottom: 62.0,
            };
            let sel = self.web_beam_subtab == idx;
            fill_rounded_rect(
                rt,
                r.left,
                r.top,
                sw,
                20.0,
                10.0,
                if sel { active_pill } else { subtle_pill },
            );
            draw_text_aligned(
                rt,
                dwrite,
                lbl,
                r.left,
                r.top,
                sw,
                20.0,
                &self.ui_font,
                10.0,
                600,
                if sel { active_text } else { muted },
                DWRITE_TEXT_ALIGNMENT_CENTER,
            );
            self.hit_rects.push(HitRect {
                rect: r,
                id: HitId::WebSubTab(idx),
            });
            sx += sw + 6.0;
        }

        if self.web_beam_subtab == 1 {
            self.draw_phone_tab(
                d2d,
                rt,
                dwrite,
                bx,
                bw,
                bh,
                fg,
                muted,
                accent,
                subtle_pill,
                active_pill,
                active_text,
            );
            return;
        }

        let tog_r = D2D_RECT_F {
            left: bx + bw - 84.0,
            top: 42.0,
            right: bx + bw - 20.0,
            bottom: 62.0,
        };
        fill_rounded_rect(
            rt,
            tog_r.left,
            tog_r.top,
            62.0,
            20.0,
            10.0,
            if self.web_drawer_open {
                active_pill
            } else {
                subtle_pill
            },
        );
        draw_text_aligned(
            rt,
            dwrite,
            if self.web_drawer_open { "Close" } else { "Open" },
            tog_r.left,
            tog_r.top,
            62.0,
            20.0,
            &self.ui_font,
            10.0,
            600,
            if self.web_drawer_open { active_text } else { fg },
            DWRITE_TEXT_ALIGNMENT_CENTER,
        );
        self.hit_rects.push(HitRect {
            rect: tog_r,
            id: HitId::WebDrawerToggleBtn,
        });

        for (idx, preset) in self.web_presets.iter().take(2).enumerate() {
            let ry = 68.0 + (idx as f32) * 38.0;
            let row_w = bw - 40.0;
            let r = D2D_RECT_F {
                left: bx + 20.0,
                top: ry,
                right: bx + 20.0 + row_w,
                bottom: ry + 34.0,
            };
            fill_squircle_rect(d2d, rt, r.left, r.top, row_w, 34.0, 12.0, subtle_pill);
            draw_text_aligned(
                rt,
                dwrite,
                &preset.name,
                r.left + 12.0,
                r.top + 2.0,
                row_w - 78.0,
                16.0,
                &self.ui_font,
                11.5,
                600,
                fg,
                DWRITE_TEXT_ALIGNMENT_LEADING,
            );
            draw_text_aligned(
                rt,
                dwrite,
                &preset.url,
                r.left + 12.0,
                r.top + 18.0,
                row_w - 78.0,
                13.0,
                &self.mono_font,
                8.0,
                400,
                muted,
                DWRITE_TEXT_ALIGNMENT_LEADING,
            );
            draw_text_aligned(
                rt,
                dwrite,
                "Open ↗",
                r.right - 64.0,
                r.top,
                52.0,
                34.0,
                &self.ui_font,
                10.0,
                600,
                accent,
                DWRITE_TEXT_ALIGNMENT_TRAILING,
            );
            self.hit_rects.push(HitRect {
                rect: r,
                id: HitId::WebOpenPreset(idx),
            });
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) unsafe fn draw_hero_live_activity_card(
    d2d: &ID2D1Factory,
    rt: &ID2D1RenderTarget,
    dwrite: &IDWriteFactory,
    ui_font: &str,
    mono_font: &str,
    bx: f32,
    y: f32,
    bw: f32,
    badge_txt: &str,
    title: &str,
    subtitle: &str,
    metric: &str,
    progress: f32,
    fg: D2D1_COLOR_F,
    muted: D2D1_COLOR_F,
    accent: D2D1_COLOR_F,
    pill_bg: D2D1_COLOR_F,
    track_col: D2D1_COLOR_F,
) {
    // Compact 60px-tall live activity card
    fill_circle(rt, bx + 18.0, y + 17.0, 13.0, pill_bg);
    draw_text_aligned(
        rt,
        dwrite,
        badge_txt,
        bx + 6.0,
        y + 17.0 - 9.0,
        24.0,
        18.0,
        mono_font,
        8.5,
        700,
        accent,
        DWRITE_TEXT_ALIGNMENT_CENTER,
    );
    draw_text_aligned(
        rt,
        dwrite,
        title,
        bx + 38.0,
        y + 5.0,
        bw - 96.0,
        15.0,
        ui_font,
        11.5,
        600,
        fg,
        DWRITE_TEXT_ALIGNMENT_LEADING,
    );
    draw_text_aligned(
        rt,
        dwrite,
        subtitle,
        bx + 38.0,
        y + 19.0,
        bw - 96.0,
        13.0,
        ui_font,
        9.5,
        400,
        muted,
        DWRITE_TEXT_ALIGNMENT_LEADING,
    );

    let ring_cx = bx + bw - 20.0;
    let ring_cy = y + 17.0;
    stroke_arc_ring(d2d, rt, ring_cx, ring_cy, 11.5, 3.0, progress, track_col, accent);
    draw_text_aligned(
        rt,
        dwrite,
        &format!("{}%", (progress.clamp(0.0, 1.0) * 100.0).round() as u32),
        ring_cx - 13.0,
        ring_cy - 7.0,
        26.0,
        14.0,
        mono_font,
        7.5,
        600,
        fg,
        DWRITE_TEXT_ALIGNMENT_CENTER,
    );

    draw_text_aligned(
        rt,
        dwrite,
        metric,
        bx + 12.0,
        y + 31.0,
        bw - 24.0,
        20.0,
        ui_font,
        14.5,
        700,
        fg,
        DWRITE_TEXT_ALIGNMENT_LEADING,
    );
    let bar_w = bw - 24.0;
    fill_rounded_rect(rt, bx + 12.0, y + 53.0, bar_w, 6.0, 3.0, track_col);
    if progress > 0.005 {
        fill_rounded_rect(
            rt,
            bx + 12.0,
            y + 53.0,
            (bar_w * progress.clamp(0.0, 1.0)).max(8.0),
            6.0,
            3.0,
            accent,
        );
    }
}

/// The music progress bar: "wave", "waveform" (bars), "dots" or a plain line.
/// Mirrored by studio/src/components/MusicBar.tsx.
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe fn draw_music_bar(
    d2d: &ID2D1Factory,
    rt: &ID2D1RenderTarget,
    style: &str,
    x: f32,
    cy: f32,
    w: f32,
    frac: f32,
    phase: f32,
    active: bool,
    fill: D2D1_COLOR_F,
    empty: D2D1_COLOR_F,
) {
    let head = w * frac;
    match style {
        "waveform" => {
            let step = 5.0;
            let count = (w / step).floor() as usize;
            for i in 0..count {
                let n = i as f32;
                let left = n * step + 1.25;
                let played = left + 1.25 <= head;
                let shape = ((n * 1.7).sin() * 0.6 + (n * 0.63 + 1.0).sin() * 0.4).abs();
                let breathe = if played {
                    0.82 + 0.18 * (phase + n * 0.9).sin()
                } else {
                    1.0
                };
                let h = (4.0 + 12.0 * shape) * breathe;
                let col = if played { fill } else { empty };
                fill_rounded_rect(rt, x + left, cy - h * 0.5, 2.5, h, 1.25, col);
            }
        }
        "dots" => {
            let step = 8.0;
            let count = (w / step).floor() as usize;
            for i in 0..count {
                let at = (i as f32 + 0.5) * step;
                let near = (-((at - head) / 11.0).powi(2)).exp();
                let r = 1.6 + near * (2.0 + 0.6 * phase.sin());
                let col = if at <= head { fill } else { empty };
                fill_circle(rt, x + at, cy, r, col);
            }
        }
        "wave" => {
            let gap = 8.0;
            if head + gap < w {
                let left = head + gap;
                fill_rounded_rect(rt, x + left, cy - 1.25, w - left, 2.5, 1.25, empty);
            }
            if head > 2.0 {
                // The wave settles to the center line at both ends.
                let steps = (head / 1.5).ceil() as usize;
                let pts: Vec<D2D_POINT_2F> = (0..=steps)
                    .map(|i| {
                        let at = head * (i as f32) / (steps as f32);
                        let ease = (at / 12.0).min((head - at) / 12.0).clamp(0.0, 1.0);
                        let y = (at / 22.0 * std::f32::consts::TAU - phase).sin() * 4.0 * ease;
                        D2D_POINT_2F { x: x + at, y: cy + y }
                    })
                    .collect();
                stroke_polyline(d2d, rt, &pts, 2.5, fill);
            }
            if !active {
                fill_circle(rt, x + head, cy, 4.5, fill);
            }
        }
        _ => {
            fill_rounded_rect(rt, x, cy - 2.5, w, 5.0, 2.5, empty);
            if head > 0.5 {
                fill_rounded_rect(rt, x, cy - 2.5, head.max(5.0), 5.0, 2.5, fill);
            }
        }
    }
    if active {
        let orb_x = x + head.clamp(4.0, (w - 4.0).max(4.0));
        fill_circle(rt, orb_x, cy, 10.5, D2D1_COLOR_F { a: 0.16 * fill.a, ..fill });
        fill_circle(rt, orb_x, cy, 7.0, fill);
    }
}

unsafe fn draw_vertical_pill_slider(
    d2d: &ID2D1Factory,
    rt: &ID2D1RenderTarget,
    rect: D2D_RECT_F,
    frac: f32,
    track_col: D2D1_COLOR_F,
    fill_col: D2D1_COLOR_F,
    icon_dark: D2D1_COLOR_F,
    icon_light: D2D1_COLOR_F,
    is_speaker: bool,
    is_muted: bool,
) {
    let w = rect.right - rect.left;
    let h = rect.bottom - rect.top;
    fill_rounded_rect(rt, rect.left, rect.top, w, h, 14.0, track_col);

    let clamped = frac.clamp(0.0, 1.0);
    let fill_h = (h * clamped).max(if clamped > 0.01 { 22.0 } else { 0.0 });
    if fill_h > 0.5 {
        fill_rounded_rect(rt, rect.left, rect.bottom - fill_h, w, fill_h, 14.0, fill_col);
    }

    let ic_col = if clamped > 0.22 { icon_dark } else { icon_light };
    let cx = rect.left + w * 0.5;
    let cy = rect.bottom - 15.0;
    if is_speaker {
        draw_speaker_icon(d2d, rt, cx, cy, clamped, is_muted, ic_col);
    } else {
        draw_sun_icon(d2d, rt, cx, cy, ic_col);
    }
}
