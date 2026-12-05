//! Experimental Dioxus mobile app proving push-to-talk audio echo over WebSocket.

mod audio;
mod pcm;
mod ws;

use dioxus::prelude::*;

use audio::AudioEngine;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AppPhase {
    Idle,
    Recording,
    Sending,
    Playing,
}

fn main() {
    dioxus::launch(app);
}

fn default_ws_url() -> String {
    std::env::var("SOUND_WS_URL")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| ws::DEFAULT_WS_URL.to_owned())
}

fn app() -> Element {
    let mut ws_url = use_signal(default_ws_url);
    let mut phase = use_signal(|| AppPhase::Idle);
    let mut status_vi = use_signal(|| "Sẵn sàng — giữ nút cam để nói".to_owned());
    let mut error_vi = use_signal(|| Option::<String>::None);
    let mut last_rtt_ms = use_signal(|| Option::<u64>::None);
    let mut last_audio_info = use_signal(|| Option::<(usize, u64)>::None);

    let audio = use_hook(AudioEngine::new);

    let stop_and_echo = {
        let audio = audio.clone();
        move || {
            if phase() != AppPhase::Recording {
                return;
            }
            phase.set(AppPhase::Sending);
            status_vi.set("Đang gửi âm thanh qua WebSocket...".to_owned());

            let url = ws_url();
            let audio_stop = audio.clone();
            let audio_play = audio.clone();

            spawn(async move {
                let pcm_result =
                    tokio::task::spawn_blocking(move || audio_stop.stop_recording()).await;
                let pcm_bytes = match pcm_result {
                    Ok(Ok(bytes)) => bytes,
                    Ok(Err(err)) => {
                        error_vi.set(Some(err.to_string()));
                        status_vi.set("Ghi âm chưa thành công — thử lại nhé.".to_owned());
                        phase.set(AppPhase::Idle);
                        return;
                    }
                    Err(join_err) => {
                        error_vi.set(Some(format!("Lỗi luồng ghi âm: {join_err}")));
                        status_vi.set("Có lỗi kỹ thuật khi dừng ghi âm.".to_owned());
                        phase.set(AppPhase::Idle);
                        return;
                    }
                };

                let echo = match ws::echo_audio(&url, pcm_bytes).await {
                    Ok(reply) => reply,
                    Err(err) => {
                        error_vi.set(Some(err.to_string()));
                        status_vi.set("Không kết nối được tới server echo.".to_owned());
                        phase.set(AppPhase::Idle);
                        return;
                    }
                };

                let byte_len = echo.audio_pcm16.len();
                let duration_ms = pcm::pcm16_duration_ms(byte_len);
                last_rtt_ms.set(Some(echo.rtt_ms));
                last_audio_info.set(Some((byte_len, duration_ms)));

                phase.set(AppPhase::Playing);
                status_vi.set("Đang phát lại giọng vừa ghi...".to_owned());

                let play_res = tokio::task::spawn_blocking(move || {
                    audio_play.play_pcm16_mono(echo.audio_pcm16)
                })
                .await;

                match play_res {
                    Ok(Ok(())) => {
                        status_vi.set("Xong! Giữ lại nút để thử lần nữa.".to_owned());
                    }
                    Ok(Err(err)) => {
                        error_vi.set(Some(err.to_string()));
                        status_vi.set("Nhận được audio nhưng phát loa thất bại.".to_owned());
                    }
                    Err(join_err) => {
                        error_vi.set(Some(format!("Lỗi luồng phát loa: {join_err}")));
                        status_vi.set("Có lỗi kỹ thuật khi phát lại.".to_owned());
                    }
                }

                phase.set(AppPhase::Idle);
            });
        }
    };

    let current_phase = phase();
    let button_bg = match current_phase {
        AppPhase::Idle => "#FF8A1F",
        AppPhase::Recording => "#E06B00",
        AppPhase::Sending | AppPhase::Playing => "#FDBA74",
    };
    let button_transform = if current_phase == AppPhase::Recording {
        "scale(1.08)"
    } else {
        "scale(1.0)"
    };
    let button_ring = if current_phase == AppPhase::Recording {
        "0 0 0 12px rgba(255, 138, 31, 0.28)"
    } else {
        "0 6px 16px rgba(255, 138, 31, 0.35)"
    };
    let button_label = match current_phase {
        AppPhase::Idle => "Giữ để nói",
        AppPhase::Recording => "Đang thu...",
        AppPhase::Sending => "Đang gửi...",
        AppPhase::Playing => "Đang phát...",
    };

    rsx! {
        div {
            style: "min-height: 100vh; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 20px; padding: 24px 16px; background: #FFF8F0; color: #1F2937; font-family: system-ui, -apple-system, sans-serif; box-sizing: border-box;",

            h1 {
                style: "margin: 0; font-size: 22px; font-weight: 700; text-align: center; color: #1F2937;",
                "Sound Island — Thử nghiệm T4.1"
            }

            div {
                style: "width: 100%; max-width: 360px; display: flex; flex-direction: column; gap: 6px;",
                label {
                    style: "font-size: 13px; font-weight: 600; color: #4B5563;",
                    "Địa chỉ WebSocket server:"
                }
                input {
                    style: "width: 100%; padding: 10px 12px; border: 1px solid #D1D5DB; border-radius: 10px; font-size: 14px; background: #FFFFFF; box-sizing: border-box;",
                    r#type: "text",
                    value: "{ws_url}",
                    oninput: move |evt| ws_url.set(evt.value()),
                }
            }

            button {
                style: "width: 96px; height: 96px; border-radius: 50%; border: none; background-color: {button_bg}; color: #FFFFFF; font-size: 15px; font-weight: 700; cursor: pointer; display: flex; align-items: center; justify-content: center; text-align: center; padding: 8px; transition: transform 120ms ease, box-shadow 120ms ease; transform: {button_transform}; box-shadow: {button_ring}; touch-action: none; user-select: none; -webkit-user-select: none; -webkit-touch-callout: none;",
                onpointerdown: {
                    let audio = audio.clone();
                    move |_| {
                        if phase() != AppPhase::Idle {
                            return;
                        }
                        error_vi.set(None);
                        match audio.start_recording() {
                            Ok(()) => {
                                phase.set(AppPhase::Recording);
                                status_vi.set("Đang ghi âm (16 kHz mono PCM)...".to_owned());
                            }
                            Err(err) => {
                                error_vi.set(Some(err.to_string()));
                                status_vi.set("Không mở được micro.".to_owned());
                            }
                        }
                    }
                },
                onpointerup: {
                    let mut stop_and_echo = stop_and_echo.clone();
                    move |_| stop_and_echo()
                },
                onpointercancel: {
                    let mut stop_and_echo = stop_and_echo.clone();
                    move |_| stop_and_echo()
                },
                onpointerleave: {
                    let mut stop_and_echo = stop_and_echo;
                    move |_| stop_and_echo()
                },
                oncontextmenu: move |evt| evt.prevent_default(),
                "{button_label}"
            }

            p {
                style: "margin: 0; font-size: 15px; font-weight: 500; text-align: center; color: #374151;",
                "{status_vi}"
            }

            div {
                style: "width: 100%; max-width: 360px; padding: 14px 16px; border-radius: 12px; background: #FFFFFF; border: 1px solid #F3E8D8; display: flex; flex-direction: column; gap: 6px; box-sizing: border-box;",
                if let Some(rtt) = last_rtt_ms() {
                    div {
                        style: "font-size: 18px; font-weight: 700; color: #D97706;",
                        "Độ trễ khứ hồi: {rtt} ms"
                    }
                } else {
                    div {
                        style: "font-size: 15px; color: #6B7280;",
                        "Độ trễ khứ hồi: — ms"
                    }
                }
                if let Some((bytes, duration_ms)) = last_audio_info() {
                    div {
                        style: "font-size: 13px; color: #6B7280;",
                        "Âm thanh: {bytes} bytes ({duration_ms} ms, 16 kHz mono PCM16)"
                    }
                }
            }

            if let Some(err) = error_vi() {
                div {
                    style: "width: 100%; max-width: 360px; padding: 12px 14px; border-radius: 10px; background: #FEF2F2; border: 1px solid #FECACA; color: #991B1B; font-size: 13px; box-sizing: border-box; word-break: break-word;",
                    "{err}"
                }
            }
        }
    }
}
