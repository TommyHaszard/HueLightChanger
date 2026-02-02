mod cli;
mod client;
mod config;
mod error;
mod matcher;
mod output;
mod types;

use crate::error::LightError;
use cli::Cli;
use client::HueClient;
use config::Config;
use error::Result;
use std::path::Path;
use std::process;
use types::TargetType;

use std::str::FromStr;

fn main() {
    // Handle SIGPIPE gracefully
    #[cfg(unix)]
    {
        unsafe {
            libc::signal(libc::SIGPIPE, libc::SIG_DFL);
        }
    }

    if let Err(e) = run() {
        output::print_error(
            &format!("{:?}", e).to_lowercase().replace(" ", "_"),
            &e.to_string(),
            vec![],
        );
        process::exit(e.exit_code());
    }
}

fn run() -> Result<()> {
    let cli = Cli::parse_args();

    // Handle --init
    if cli.init {
        let path = Config::create_template()?;
        eprintln!("Created config template at: {}", path.display());
        eprintln!("Edit this file with your Hue URL and username");
        return Ok(());
    }

    // Load config
    let config_path = cli
        .config
        .as_ref()
        .map(|p| Path::new(p).to_path_buf())
        .or_else(Config::default_path)
        .ok_or_else(|| LightError::Config("Cannot determine config path".to_string()))?;

    if !config_path.exists() {
        return Err(LightError::Config(format!(
            "Config not found at {}. Run 'light --init' to create one.",
            config_path.display()
        )));
    }

    let config = Config::from_file(&config_path)?;
    let client = HueClient::new(&config)?;

    // Handle --list
    if cli.rooms {
        let rooms = client.list_rooms()?;
        output::print_rooms(&rooms);
        return Ok(());
    }

    if cli.list {
        let lights = client.list_lights()?;
        output::print_lights(&lights);
        return Ok(());
    }

    //Handle --set_scene
    if let Some(ref args) = cli.set_scene {
        let target_group = &args[0];
        let scene_id = &args[1];

        let result = client.set_scene_for_group(target_group, scene_id)?;
        output::print_response(&result);
        return Ok(());
    }

    // Handle --scenes
    if let Some(ref target) = cli.scenes {
        let scenes = client.list_scenes_for_room(target)?;
        output::print_scenes(&scenes);
        return Ok(());
    }

    //Handle --set_scene
    if let Some(ref args) = cli.set_scene {
        let target_group = &args[0];
        let scene_id = &args[1];

        let result = client.set_scene_for_group(target_group, scene_id)?;
        output::print_response(&result);
        return Ok(());
    }

    // Handle --on
    if let Some(ref args) = cli.on {
        let target_type = &args[0];
        let target = &args[1];

        let target_type = TargetType::from_str(target_type)?;

        let result = match target_type {
            TargetType::Light => client.toggle_light(target, Some(true))?,
            TargetType::Room => client.toggle_room(target, Some(true))?,
        };

        output::print_response(&result);
        return Ok(())
    }

    // Handle --off
    if let Some(ref args) = cli.off {
       let target_type = &args[0];
        let target = &args[1];

        let target_type = TargetType::from_str(target_type)?;

        let result = match target_type {
            TargetType::Light => client.toggle_light(target, Some(false))?,
            TargetType::Room => client.toggle_room(target, Some(false))?,
        };


        output::print_response(&result);
        return Ok(())
    }

    // Handle --toggle
    if let Some(ref args) = cli.toggle {
        let target_type = &args[0];
        let target = &args[1];

        let target_type = TargetType::from_str(target_type)?;

        let result = match target_type {
            TargetType::Light => client.toggle_light(target, None)?,
            TargetType::Room => client.toggle_room(target, None)?,
        };

        output::print_response(&result);
        return Ok(())
    }

    // Handle --brightness
    if let Some(ref args) = cli.brightness {
        todo!();
        //let target = &args[0];
        //let level: u8 = args[1]
        //    .parse()
        //    .map_err(|_| LightError::Config("Brightness must be 0-100".to_string()))?;

        //let entity_id = matcher.resolve(target)?;
        //let result = client.set_brightness(&entity_id, level)?;
        //output::print_action(&result);
        //return Ok(());
    }

    // Handle --color
    if let Some(ref args) = cli.color {
        todo!();
        //let target = &args[0];
        //let color = &args[1];

        //let entity_id = matcher.resolve(target)?;
        //let result = client.set_color(&entity_id, color)?;
        //output::print_action(&result);
        //return Ok(());
    }

    // No action specified
    eprintln!("No action specified. Use --help for usage.");
    process::exit(1);
}
