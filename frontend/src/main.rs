// SPDX-License-Identifier: MIT OR Apache-2.0
//! TPT Cambium frontend — a Leptos single-page app compiled to wasm32.
//!
//! Talks to `cambium-gateway` over the `/ws` WebSocket (see `apps/tpt-cambium/
//! src/server.rs`). Built with `trunk` (see `just build-frontend`). This is the
//! Phase 1 chat UI; later phases add dashboard views per organ.

use leptos::*;
use leptos::logging::log;
use gloo_net::websocket::{Message, WebSocket};

const WS_URL: &str = "ws://localhost:8080/ws";

#[component]
fn Chat() -> impl IntoView {
    let (messages, set_messages) = create_signal(Vec::<String>::new());
    let (input, set_input) = create_signal(String::new());
    let (connected, set_connected) = create_signal(false);

    create_effect(move |_| {
        spawn_local(async move {
            match WebSocket::open(WS_URL) {
                Ok(ws) => {
                    set_connected.set(true);
                    let writer = ws.clone();
                    ws.set_on_message(move |msg| match msg {
                        Message::Text(t) => {
                            set_messages.update(|m| m.push(t));
                        }
                        _ => {}
                    });
                    ws.set_on_close(move |_| set_connected.set(false));
                    // Keep the writer alive for send().
                    set_on_send(move |text: String| {
                        let _ = writer.send(Message::Text(text));
                    });
                }
                Err(e) => log!("websocket open failed: {:?}", e),
            }
        });
    });

    // Stored callback for sending (kept simple for the Phase 1 scaffold).
    let send = move |_: ev::MouseEvent| {
        let text = input.get();
        let text = text.trim().to_string();
        if text.is_empty() {
            return;
        }
        set_messages.update(|m| m.push(format!("you: {text}")));
        set_input.set(String::new());
        WITH_SEND.with(|w| {
            if let Some(f) = &*w.borrow() {
                f(text);
            }
        });
    };

    view! {
        <div class="app">
            <h1>"TPT Cambium — ORACLE"</h1>
            <p class=move || if connected.get() { "online" } else { "offline" }>
                {move || if connected.get() { "connected" } else { "disconnected" }}
            </p>
            <div class="log">
                {move || messages.get().into_iter().map(|m| view! { <div>{m}</div> }).collect_view()}
            </div>
            <input
                type="text"
                placeholder="Ask ORACLE…"
                prop:value=move || input.get()
                on:input=move |e| set_input.set(event_target_value(&e))
                on:keyup=move |e| {
                    if let ev::KeyboardEvent { key: "Enter", .. } = e { send(e); }
                }
            />
            <button on:click=send>"Send"</button>
        </div>
    }
}

// Simple single-slot sender holder (Phase 1 scaffold; a real app would thread
// the writer through context).
thread_local! {
    static WITH_SEND: std::cell::RefCell<Option<Box<dyn Fn(String)>>> =
        std::cell::RefCell::new(None);
}

fn set_on_send(f: impl Fn(String) + 'static) {
    WITH_SEND.with(|w| *w.borrow_mut() = Some(Box::new(f)));
}

fn main() {
    console_error_panic_hook::set_once();
    mount_to_body(|| view! { <Chat/> });
}
