use yew::prelude::*;
use gloo_net::websocket::{futures::WebSocket, Message};
use wasm_bindgen_futures::spawn_local;
use futures::{StreamExt, SinkExt};
use serde::{Deserialize, Serialize};
use std::rc::Rc;
use core::cell::RefCell;

#[derive(Serialize, Deserialize, Clone, Debug)]
struct ChatMessage {
    sender: String,
    content: String,
}

#[function_component(App)]
fn app() -> Html {
    let messages = use_state(Vec::new);
    let ws = use_mut_ref(|| None);
    let input_value = use_state(String::new);

    {
        let messages = messages.clone();
        let ws_clone = ws.clone();
        use_effect_with_deps(move |_| {
            let mut websocket = WebSocket::open("ws://127.0.0.1:8080").unwrap();
            let (write, mut read) = websocket.split();
            
            *ws_clone.borrow_mut() = Some(Rc::new(RefCell::new(write)));

            spawn_local(async move {
                while let Some(msg) = read.next().await {
                    if let Ok(Message::Text(text)) = msg {
                        // Parse incoming JSON
                        if let Ok(chat_msg) = serde_json::from_str::<ChatMessage>(&text) {
                            let mut new_msgs = (*messages).clone();
                            new_msgs.push(chat_msg);
                            messages.set(new_msgs);
                        }
                    }
                }
            });
            || ()
        }, ());
    }

    let oninput = {
        let input_value = input_value.clone();
        Callback::from(move |e: InputEvent| {
            let input: web_sys::HtmlInputElement = e.target_unchecked_into();
            input_value.set(input.value());
        })
    };

    let onclick = {
        let input_value = input_value.clone();
        let ws = ws.clone();
        Callback::from(move |_| {
            let text = (*input_value).clone();
            if !text.is_empty() {
                // Use .borrow().as_ref() to peek inside without holding a mutable lock
                if let Some(ws_writer_rc) = ws.borrow().as_ref() {
                    // Clone the Rc pointer so it can live indefinitely in the background task
                    let ws_writer_clone = ws_writer_rc.clone();
                    
                    // Format outgoing message as JSON
                    let msg = ChatMessage {
                        sender: "Roben".to_string(), 
                        content: text,
                    };
                    let json_msg = serde_json::to_string(&msg).unwrap();
                    
                    spawn_local(async move {
                        // Borrow mutably exactly when we need to send the message inside the task!
                        ws_writer_clone.borrow_mut().send(Message::Text(json_msg)).await.unwrap();
                    });
                }
                input_value.set(String::new());
            }
        })
    };

    html! {
        <div class="chat-container">
            <h2>{ "☕ Roben's RISTEK Coffee Lounge" }</h2>
            <div class="messages">
                { for messages.iter().map(|m| html! { 
                    <div class="msg-blob">
                        <span class="sender">{ format!("{}: ", m.sender) }</span>
                        <span>{ &m.content }</span>
                    </div> 
                }) }
            </div>
            <div class="input-area">
                <input type="text" value={(*input_value).clone()} {oninput} placeholder="Discuss your latest project..." />
                <button {onclick}>{ "Send" }</button>
            </div>
        </div>
    }
}

fn main() {
    yew::Renderer::<App>::new().render();
}