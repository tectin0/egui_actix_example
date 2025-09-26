use std::sync::{
    Arc,
    mpsc::{Receiver, Sender},
};

use futures::future;
use reqwest::Client;

pub struct App {
    client: Arc<Client>,
    input: String,
    output: Option<f64>,
    receiver: Receiver<f64>,
    sender: Sender<f64>,
}

impl Default for App {
    fn default() -> Self {
        let (sender, receiver) = std::sync::mpsc::channel();

        Self {
            client: Arc::new(Client::new()),
            input: String::new(),
            output: None,
            receiver,
            sender,
        }
    }
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        Self::default()
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        if let Ok(output) = self.receiver.try_recv() {
            self.output = Some(output);
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Hello World!");
            if ui
                .button("Request")
                .on_hover_text("Click to request")
                .clicked()
            {
                let client = self.client.clone();

                execute(async move {
                    let response = client
                        .get("http://127.0.0.1:3422/backend/request")
                        .send()
                        .await;
                });
            }

            ui.text_edit_singleline(&mut self.input);

            if ui
                .button("Worker One")
                .on_hover_text("Click to call worker one")
                .clicked()
            {
                let client = self.client.clone();
                let input = self.input.clone();
                let sender = self.sender.clone();

                execute(async move {
                    let response = client
                        .post("http://127.0.0.1:3422/backend/worker_one")
                        .body(input)
                        .send()
                        .await;

                    let response_text = response.unwrap().text().await.unwrap();

                    log::info!("Response: {:?}", response_text);

                    let sum = response_text.parse::<f64>().unwrap_or(0.0);

                    sender.send(sum).unwrap();
                });
            }

            if let Some(output) = self.output {
                ui.label(format!("Output: {}", output));
            }
        });
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub trait ExecuteFuture: Future<Output = ()> + Send {}

#[cfg(target_arch = "wasm32")]
pub trait ExecuteFuture: Future<Output = ()> {}

#[cfg(not(target_arch = "wasm32"))]
impl<F: Future<Output = ()> + Send> ExecuteFuture for F {}

#[cfg(target_arch = "wasm32")]
impl<F: Future<Output = ()>> ExecuteFuture for F {}

pub fn execute<F: ExecuteFuture + 'static>(f: F) {
    #[cfg(not(target_arch = "wasm32"))]
    futures::executor::block_on(f);

    #[cfg(target_arch = "wasm32")]
    wasm_bindgen_futures::spawn_local(f);
}
