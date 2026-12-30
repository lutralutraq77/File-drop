//! File-drop's background program. It has no window, and sleeps until something happens.

use background::{Server, claim, place};
use contract::On;
use made_up::MadeUp;

fn main() -> std::io::Result<()> {
    let Some(claimed) = claim(&place()?)? else {
        println!("File-drop is already running.");
        return Ok(());
    };
    // DEMO: the real engine comes here.
    Server::new(claimed, Box::new(MadeUp::new(On::Computer))).run()
}
