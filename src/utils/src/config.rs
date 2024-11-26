use serde::Deserialize;
use std::fs;

#[derive(Deserialize, Debug)]
pub struct ServerConfig {
    pub server_address: String,
    pub ports: Vec<u16>,
    pub default_server_name: String,
    pub error_pages: Option<std::collections::HashMap<String, String>>,
    pub client_body_limit: Option<usize>,
    pub routes: Vec<RouteConfig>,
}

#[derive(Deserialize, Debug)]
pub struct RouteConfig {
    pub path: String,
    pub methods: Option<Vec<String>>,
    pub root_directory: Option<String>,
    pub default_file: Option<String>,
    pub cgi: Option<std::collections::HashMap<String, String>>,
    pub directory_listing: Option<bool>,
    pub redirection: Option<Redirection>,
}

#[derive(Deserialize, Debug)]
pub struct Redirection {
    pub enabled: bool,
    pub to: String,
}

/* 
use serde::Deserialize;
use std::{fs, io};

#[derive(Deserialize, Debug)]
pub struct ServerConfig {
    pub server_address: String,
    pub ports: Vec<u16>,
    pub default_server_name: String,
    pub error_pages: Option<std::collections::HashMap<String, String>>,
    pub client_body_limit: Option<usize>,
    pub routes: Vec<RouteConfig>,
}

#[derive(Deserialize, Debug)]
pub struct RouteConfig {
    pub path: String,
    pub methods: Option<Vec<String>>,
    pub root_directory: Option<String>,
    pub default_file: Option<String>,
    pub cgi: Option<std::collections::HashMap<String, String>>,
    pub directory_listing: Option<bool>,
    pub redirection: Option<Redirection>,
}

#[derive(Deserialize, Debug)]
pub struct Redirection {
    pub enabled: bool,
    pub to: String,
}
 */