use clap::{Parser, Subcommand};

mod server;
mod client;
mod protocol;

#[derive(Parser)]
#[command(name = "InputShare")]
#[command(about = "Share keyboard, mouse, and gamepad across local network", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Server {
        #[arg(short, long, default_value = "7878")]
        port: u16,
        #[arg(long)]
        password: Option<String>,
    },
    Client {
        #[arg(short, long)]
        host: Option<String>,
        #[arg(short, long, default_value = "7878")]
        port: u16,
        #[arg(long)]
        password: Option<String>,
    },
}

#[tokio::main]
async fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Server { port, password } => {
            println!("Starting InputShare Server on port {}", port);
            if password.is_some() {
                println!("Authentication: ENABLED");
            } else {
                println!("Authentication: DISABLED (use --password to enable)");
            }
            server::run(port, password).await;
        }
        Commands::Client { host, port, password } => {
            if let Some(h) = host {
                println!("Connecting to {}:{}", h, port);
                client::run(&h, port, password).await;
            } else {
                println!("Discovering servers on local network...");
                client::discover_and_connect(port, password).await;
            }
        }
    }
}
