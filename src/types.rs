use std::{str::FromStr};

use serde::{Deserialize, Serialize};

use crate::error::LightError;

pub enum TargetType {
    Light,
    Room
}

impl FromStr for TargetType {
    type Err = LightError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "room" => Ok(TargetType::Room),
            "Room" => Ok(TargetType::Room),
            "light" => Ok(TargetType::Light),
            "Light" => Ok(TargetType::Light),
            _ => Err(LightError::NotFound(format!("Failed to parse {} to Type enum", s)))
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Light {
    #[serde(skip_deserializing)]
    pub id: String,
    pub name: String,
    pub state: State, 
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct State {
    pub on: bool,
    pub bri: u8,
    #[serde(default)]
    pub hue: Option<u16>,
    #[serde(default)]
    pub sat: Option<u8>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Room {
    #[serde(skip_deserializing)]
    pub id: String,
    pub name: String,
    pub lights: Vec<String>,
    #[serde(rename(deserialize = "action"))]
    pub state: State,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Scene {
    #[serde(skip_deserializing)]
    pub id: String,
    pub name: String,
    pub group: String,
    pub lights: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ClientResponse {
    pub status: u16,
    pub message: String,
    pub success: bool,
}

impl From<reqwest::blocking::Response> for ClientResponse {
    fn from(value: reqwest::blocking::Response) -> Self {
        Self {
            success: value.status().is_success(),
            status: value.status().as_u16(),
            message: value.text().unwrap_or("No Response Provided".to_string()),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct ErrorOutput {
    pub error: String,
    pub message: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub suggestions: Vec<String>,
}

pub trait WithId {
     fn with_id(self, id: String) -> Self;

}

impl WithId for Room {
    fn with_id(mut self, id: String) -> Self {
        self.id = id;
        self
    }
}

impl WithId for Light {
    fn with_id(mut self, id: String) -> Self {
        self.id = id;
        self
    }
}
