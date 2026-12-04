//! Kite invocation file
//!
//! Uses tokio as futures executor
//!

// import tokio::main separately
use tokio::main as tokio_main;

// Make the asynchronous main function
#[tokio_main]

// Return a io::Result<()>
async fn main() -> std::io::Result<()> {
    println!("Starting kite tui! 🪁");

    Ok(())
}
