use tauri::App;
use crate::tray;
use crate::window;

pub fn setup(app: &mut App) -> Result<(), Box<dyn std::error::Error>> {
    let app_handle = app.handle();
    
    // setup tray
    tray::setup_tray(&app_handle)?;
    
    // setup window event listener
    window::setup_window_events(&app_handle)?;
    
    Ok(())
}
