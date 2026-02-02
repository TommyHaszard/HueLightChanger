use crate::config::Config;
use crate::error::Result;
use crate::types::{ClientResponse, Light, Room, Scene};
use reqwest::blocking::Client;
use serde_json::json;
use std::collections::HashMap;
use std::time::Duration;
use crate::types::WithId;

type RoomCollection = HashMap<String, Room>;
type LightCollection = HashMap<String, Light>;
type SceneCollection = HashMap<String, Scene>;

pub struct HueClient {
    client: Client,
    base_url: String,
    username: String,
}

impl HueClient {
    pub fn new(config: &Config) -> Result<Self> {
        let username = config
            .hue_config
            .username
            .clone()
            .unwrap_or("Unknown".to_string());

        let client = Client::builder()
            .danger_accept_invalid_certs(true)
            .timeout(Duration::from_secs(config.hue_config.timeout))
            .build()?;

        let base_url = config.hue_config.url.trim_end_matches('/').to_string();

        Ok(Self {
            client,
            base_url,
            username,
        })
    }

    pub fn list_lights(&self) -> Result<Vec<Light>> {
        let light_map: LightCollection = self
            .client
            .get(format!("{}/api/{}/lights", self.base_url, self.username))
            .send()?
            .json()?;

        let lights: Vec<Light> = light_map
            .into_iter()
            .map(|(id, mut light)| {
                light.id = id;
                light
            })
            .collect();

        Ok(lights)
    }

    pub fn list_rooms(&self) -> Result<Vec<Room>> {
        let room_map: RoomCollection = self
            .client
            .get(format!("{}/api/{}/groups", self.base_url, self.username))
            .send()?
            .json()?;

        let lights = self.list_lights()?;

        let light_id_to_name: HashMap<String, String> = lights
            .into_iter()
            .map(|light| (light.id, light.name))
            .collect();

        let rooms: Vec<Room> = room_map
            .into_iter()
            .map(|(id, mut room)| {
                room.id = id;
                room.lights = room
                    .lights
                    .into_iter()
                    .filter_map(|light_id| light_id_to_name.get(&light_id).cloned())
                    .collect();
                room
            })
            .collect();

        Ok(rooms)
    }

    pub fn list_scenes(&self) -> Result<Vec<Scene>> {
        let scene_map: SceneCollection = self
            .client
            .get(format!("{}/api/{}/scenes", self.base_url, self.username))
            .send()?
            .json()?;

        let scenes: Vec<Scene> = scene_map
            .into_iter()
            .map(|(id, mut scene)| {
                scene.id = id;
                scene
            })
            .collect();

        Ok(scenes)
    }

    pub fn list_scenes_for_room(&self, group_id: &str) -> Result<Vec<Scene>> {
        let scenes = self.list_scenes()?;

        let filtered_scenes: Vec<Scene> = scenes
            .into_iter()
            .filter(|scene| scene.group == group_id)
            .collect();

        Ok(filtered_scenes)
    }

    pub fn set_scene_for_group(&self, group_id: &str, scene_id: &str) -> Result<ClientResponse> {
        let response = self
            .client
            .put(format!(
                "{}/api/{}/groups/{}/action",
                self.base_url, self.username, group_id
            ))
            .json(&json!({
                "scene": scene_id
            }))
            .send()?;

        Ok(ClientResponse::from(response))
    }

    pub fn get_light(&self, id: &str) -> Result<Light> {
        let light = self
            .client
            .get(format!(
                "{}/api/{}/lights/{}",
                self.base_url, self.username, id
            ))
            .send()?
            .json::<Light>()?
            .with_id(id.to_string());

        Ok(light)
    }

    pub fn get_room(&self, id: &str) -> Result<Room> {
        let room = self
            .client
            .get(format!(
                "{}/api/{}/groups/{}",
                self.base_url, self.username, id
            ))
            .send()?
            .json::<Room>()?
            .with_id(id.to_string());

        Ok(room)
    }

    pub fn toggle_light(&self, id: &str, state_opt: Option<bool>) -> Result<ClientResponse> {
        let state = match state_opt {
            Some(state) => state,
            None => {
                let room = self.get_room(id)?;
                !room.state.on
            }
        };

        let response = self
            .client
            .put(format!(
                "{}/api/{}/lights/{}/action",
                self.base_url, self.username, id
            ))
            .json(&json!({
                "on": state
            }))
            .send()?;

        Ok(ClientResponse::from(response))
    }

    pub fn toggle_room(&self, id: &str, state_opt: Option<bool>) -> Result<ClientResponse> {
        let state = match state_opt {
            Some(state) => state,
            None => {
                let room = self.get_room(id)?;
                !room.state.on
            }
        };

        let response = self
            .client
            .put(format!(
                "{}/api/{}/groups/{}/action",
                self.base_url, self.username, id
            ))
            .json(&json!({
                "on": state
            }))
            .send()?;

        Ok(ClientResponse::from(response))
    }
}
