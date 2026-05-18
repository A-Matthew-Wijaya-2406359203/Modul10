use futures_util::StreamExt;
use gloo_net::websocket::{futures::WebSocket, Message};
use wasm_bindgen_futures::spawn_local;
use web_sys::HtmlInputElement;
use yew::prelude::*;

const WS_URL: &str = "ws://127.0.0.1:8080";

#[function_component(App)]
fn app() -> Html {
    let messages = use_state(Vec::<String>::new);
    let input = use_state(String::new);
    let ws = use_mut_ref(|| None::<WebSocket>);

    {
        let messages = messages.clone();
        let ws = ws.clone();
        use_effect_with((), move |_| {
            if let Ok(socket) = WebSocket::open(WS_URL) {
                let (_, mut read) = socket.split();
                *ws.borrow_mut() = Some(socket);

                spawn_local(async move {
                    while let Some(Ok(Message::Text(text))) = read.next().await {
                        let mut next = (*messages).clone();
                        next.push(text);
                        messages.set(next);
                    }
                });
            }
            || ()
        });
    }

    let oninput = {
        let input = input.clone();
        Callback::from(move |e: InputEvent| {
            let value = e.target_unchecked_into::<HtmlInputElement>().value();
            input.set(value);
        })
    };

    let onsubmit = {
        let input = input.clone();
        let ws = ws.clone();
        Callback::from(move |e: SubmitEvent| {
            e.prevent_default();
            let text = (*input).trim().to_string();
            if text.is_empty() {
                return;
            }
            if let Some(socket) = ws.borrow_mut().as_mut() {
                let _ = socket.send(Message::Text(text));
            }
            input.set(String::new());
        })
    };

    html! {
        <main class="app-shell">
            <section class="hero">
                <h1>{ "Rust Relay Room" }</h1>
                <p>{ "Selamat datang di webchat async. Ketik pesan dan lihat broadcast berjalan realtime." }</p>
                <small>{ format!("Connected endpoint: {WS_URL}") }</small>
            </section>
            <section class="chat-card">
                <form class="composer" onsubmit={onsubmit}>
                    <input value={(*input).clone()} oninput={oninput} placeholder="Say something to the room..." />
                    <button type="submit">{ "Send" }</button>
                </form>
                <ul class="messages">
                    { for messages.iter().map(|msg| html! { <li>{ format!("💬 {msg}") }</li> }) }
                </ul>
            </section>
        </main>
    }
}

fn main() {
    yew::Renderer::<App>::new().render();
}
