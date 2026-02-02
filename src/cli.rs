use clap::Parser;

#[derive(Parser, Debug)]
#[command(name = "light")]
#[command(about = "Control smart home lights via Hue")]
#[command(version)]
pub struct Cli {
    /// List all lights
    #[arg(long)]
    pub list: bool,

    /// List rooms/groups instead of individual lights
    #[arg(long)]
    pub rooms: bool,

    /// List the scenes for a room
    #[arg(long, value_name = "TARGET", num_args = 1)]
    pub scenes: Option<String>,

    /// List the scenes for a room
    #[arg(long, value_name = "TARGET_GROUP SCENE_ID", num_args = 2)]
    pub set_scene: Option<Vec<String>>,

    /// Turn light(s) on
    #[arg(long, value_name = "TYPE TARGET",num_args = 2)]
    pub on: Option<Vec<String>>,

    /// Turn light(s) off
    #[arg(long, value_name = "TYPE TARGET", num_args = 2)]
    pub off: Option<Vec<String>>,

    /// Toggle light(s)
    #[arg(long, value_name = "TYPE TARGET", num_args = 2)]
    pub toggle: Option<Vec<String>>,

    /// Set brightness (0-100)
    #[arg(long, value_name = "TYPE TARGET LEVEL", num_args = 3)]
    pub brightness: Option<Vec<String>>,

    /// Set color (hex #rrggbb or kelvin temperature)
    #[arg(long, value_name = "TYPE TARGET COLOR", num_args = 3)]
    pub color: Option<Vec<String>>,

    /// Create a template config file
    #[arg(long)]
    pub init: bool,

    /// Path to config file
    #[arg(long, value_name = "PATH")]
    pub config: Option<String>,
}

impl Cli {
    pub fn parse_args() -> Self {
        Cli::parse()
    }
}
