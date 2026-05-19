## Experiment 3: WebChat using Yew & Bonus Server

![Yew WebChat Output](Experiment%203.png)

**Explanation of Creativity (Experiment 3.2):**
For the frontend, I utilized Yew and WebAssembly to build a functional chat interface. Inspired by the World Economic Forum article stating that creativity is the key to competing with AI, I stepped away from the standard rigid, terminal-like web designs. Instead, I created "Roben's RISTEK Coffee Lounge", a warm, cafe-themed developer environment using a custom beige and brown color palette, rounded borders, and a clean, shadow-lifted chat container to make the UI feel welcoming and modern.

**Bonus: Changing the WebSocket Server to Rust:**
To connect this Yew client to the Rust server from Tutorial 2, I had to update the communication format. The original Yew tutorial relied on a JavaScript (Node.js) server. However, I integrated `serde_json` into both the Yew frontend and the Tokio backend. 

When a user types a message, the Yew client serializes it into a strict JSON payload (`{"sender": "Roben", "content": "..."}`) and sends it via `gloo_net`. I modified the `broadcast_chat` Tokio server to receive this raw text and broadcast it directly to all connected clients without altering it. The Yew client then deserializes the incoming JSON back into a Rust struct to map the data onto the UI.

**Opinion on Rust vs. JavaScript (Node.js) Server:**
I strongly prefer the Rust implementation over the JavaScript version. While Node.js is incredibly common for WebSockets due to its event-driven nature, Rust's strict type system (`Result` and `Option` enums) forces you to handle connection drops and parsing errors upfront, eliminating unexpected runtime crashes. Furthermore, Rust's lack of a garbage collector ensures consistent, ultra-low latency for message broadcasting, which is critical for real-time chat infrastructure.