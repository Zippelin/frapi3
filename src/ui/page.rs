pub mod client;
pub mod server;
pub mod settings;

#[derive(PartialEq)]
pub enum FrapiPages {
    Client,
    Server,
    Settings,
}
