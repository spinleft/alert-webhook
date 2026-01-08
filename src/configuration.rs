#[derive(Debug, Clone, serde::Deserialize, serde::Serialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum MonitorType {
    Vacuum,
    Temperature,
    Flow,
}

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
pub struct MonitoringItem {
    pub name: String,
    #[serde(rename = "type")]
    pub monitor_type: MonitorType,
    #[serde(default)]
    pub display_name: Option<String>,
}

#[derive(serde::Deserialize)]
pub struct Settings {
    pub webhook_port: u16,
    pub source_url: String,
    pub check_interval_secs: u64,
    pub monitoring_items: Vec<MonitoringItem>,
}

pub fn get_configuration() -> Result<Settings, config::ConfigError> {
    let base_path = std::env::current_dir().expect("Failed to determine the current directory.");
    let configuration_directory = base_path.join("configuration");

    let settings = config::Config::builder()
        .add_source(config::File::from(
            configuration_directory.join("base.yaml"),
        ))
        .build()?;

    let configuration = settings.try_deserialize::<Settings>()?;
    Ok(configuration)
}
