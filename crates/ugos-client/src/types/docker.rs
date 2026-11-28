//! Docker container and image management types.

use serde::{Deserialize, Serialize};

use super::common::null_vec_as_empty;

// ── Overview ────────────────────────────────────────────────────────

/// Docker engine overview from `ObtainOverviewInfo`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DockerOverview {
    /// Total container count.
    pub container_count: i64,
    /// Running container count.
    pub run_container_count: i64,
    /// Total image count.
    pub image_count: i64,
    /// Host memory used in bytes.
    pub memory_used: i64,
    /// Host total memory in bytes.
    pub total_memory: i64,
    /// Container memory used in bytes.
    pub container_memory: i64,
    /// Host CPU usage percentage.
    pub cpu_used: i64,
    /// Container CPU usage percentage.
    pub container_cpu_used: i64,
    /// Docker engine running.
    pub status: bool,
    /// Compose project count.
    #[serde(default)]
    pub project_counr: i64,
    /// Running compose project count.
    #[serde(default)]
    pub run_project_counr: i64,
}

// ── Container ───────────────────────────────────────────────────────

/// Container summary from `ContainerListV2`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Container {
    /// Container name.
    #[serde(default)]
    pub name: String,
    /// Container ID.
    #[serde(default)]
    pub container_id: String,
    /// Image ID.
    #[serde(default)]
    pub image_id: String,
    /// Image name.
    #[serde(default)]
    pub image_name: String,
    /// Image version/tag.
    #[serde(default)]
    pub version: String,
    /// Container status (e.g. "running", "exited").
    #[serde(default)]
    pub status: String,
    /// Compose project name (empty if standalone).
    #[serde(default)]
    pub project_name: String,
    /// Creation timestamp.
    #[serde(default)]
    pub create_at: i64,
    /// Application label.
    #[serde(default)]
    pub application: String,
}

fn zero_number() -> serde_json::Number {
    serde_json::Number::from(0)
}

/// Detailed container configuration from `GetContainerById`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[allow(clippy::struct_excessive_bools)]
pub struct ContainerDetail {
    /// Image name.
    #[serde(default)]
    pub image_name: String,
    /// Image ID.
    #[serde(default)]
    pub image_id: String,
    /// Image version/tag.
    #[serde(default)]
    pub image_version: String,
    /// Full image reference (e.g. "nginx:latest").
    #[serde(default)]
    pub tag: String,
    /// Container name.
    #[serde(default)]
    pub container_name: String,
    /// CPU limit (0 = unlimited). The live API sends an integer for limits
    /// set in the UI but a fractional number (`0.5`) for a compose `cpus:`
    /// value, so this keeps the JSON number as it came and sends it back
    /// unchanged on update or clone.
    #[serde(default = "zero_number")]
    pub cpu_limit: serde_json::Number,
    /// Memory limit in bytes (0 = unlimited).
    #[serde(default)]
    pub mem_limit: i64,
    /// No resource restrictions.
    #[serde(default)]
    pub no_restrictions: bool,
    /// Network mode (e.g. "bridge", "host").
    #[serde(default)]
    pub network_mode: String,
    /// Hardware acceleration enabled.
    #[serde(default)]
    pub hardware_acceleration: bool,
    /// Privileged mode.
    #[serde(default)]
    pub privileged_mode: bool,
    /// Restart policy.
    #[serde(default)]
    pub abnormal_reset: bool,
    /// GPU device IDs passed through to the container (empty if none).
    #[serde(default, deserialize_with = "null_vec_as_empty")]
    pub gpu_ids: Vec<String>,
    /// Bridge/macvlan subnet assignment. Required by the UGOS backend even
    /// for the default `bridge` network — omitting it was not tested and
    /// may be rejected.
    #[serde(default, deserialize_with = "null_vec_as_empty")]
    pub subnet_settings: Vec<SubnetSetting>,
    /// Whether the container should run after creation.
    #[serde(default)]
    pub run_container: bool,
    /// Port mappings.
    #[serde(default, deserialize_with = "null_vec_as_empty")]
    pub port_mapping: Vec<PortMapping>,
    /// Volume mounts.
    pub volumes: Option<Vec<serde_json::Value>>,
    /// Environment variables.
    #[serde(default, deserialize_with = "null_vec_as_empty")]
    pub environment_variables: Vec<EnvVar>,
    /// Container run command.
    #[serde(default, deserialize_with = "null_vec_as_empty")]
    pub container_run_command: Vec<String>,
    /// Linux capabilities. The live API has been observed sending `null`
    /// here (not an empty array) when none are set, hence `Option`.
    #[serde(default)]
    pub perm_and_func: Option<Vec<String>>,
    /// Compose project name.
    #[serde(default)]
    pub project_name: String,
}

/// Network/subnet assignment for a container, sent alongside `network_mode`.
///
/// Live-captured from `CreateContainer`: even the default `bridge` network
/// is sent explicitly as `{networkName: "bridge", subnet: "172.17.0.0/16"}`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SubnetSetting {
    /// Network name (e.g. "bridge", or a custom/macvlan network name).
    pub network_name: String,
    /// CIDR subnet for this network.
    pub subnet: String,
}

/// A single container port mapping.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PortMapping {
    /// Port on the NAS host (the UGOS UI auto-assigns one if left at 0).
    pub nas_port: i64,
    /// Port inside the container.
    pub container_port: i64,
    /// Protocol: "tcp" or "udp".
    pub port_type: String,
}

/// Environment variable key-value pair.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnvVar {
    /// Variable name.
    #[serde(default)]
    pub variable: String,
    /// Variable value (UGOS calls this "price").
    #[serde(default)]
    pub price: String,
}

/// Paginated container list response.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ContainerPage {
    /// Total containers (unfiltered).
    #[serde(default)]
    pub original_total: i64,
    /// Containers on this page.
    #[serde(default)]
    pub result: Option<Vec<Container>>,
    /// Total containers (filtered).
    #[serde(default)]
    pub total: i64,
}

// ── Image ───────────────────────────────────────────────────────────

/// Docker image from `ShowLocalImageV2`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DockerImage {
    /// Image ID (sha256:...).
    #[serde(default)]
    pub image_id: String,
    /// Image reference (e.g. "hello-world:latest").
    #[serde(default)]
    pub image_ref: String,
    /// Image name (e.g. "hello-world").
    #[serde(default)]
    pub image_name: String,
    /// Image size in bytes.
    #[serde(default)]
    pub image_size: i64,
    /// Image tag (e.g. "latest").
    #[serde(default)]
    pub image_version: String,
    /// Pull status (1 = ready).
    #[serde(default)]
    pub status: i64,
    /// Creation timestamp.
    #[serde(default)]
    pub create: i64,
}

/// Paginated image list response.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImagePage {
    /// Total images.
    #[serde(default)]
    pub original_total: i64,
    /// Images on this page.
    #[serde(default)]
    pub result: Option<Vec<DockerImage>>,
}

// ── Compose Project ─────────────────────────────────────────────────

/// Compose project from `GetProjectListV3`/`GetProjectInfoV2`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ComposeProject {
    /// Project name.
    #[serde(default)]
    pub name: String,
    /// Storage path on the NAS (e.g. `/volume1/docker/<name>`).
    #[serde(default)]
    pub path: String,
    /// Project status (observed: 1 = up).
    #[serde(default)]
    pub status: i64,
    /// Total container count.
    #[serde(default)]
    pub container_sum: i64,
    /// Running container count.
    #[serde(default)]
    pub run_container_sum: i64,
    /// Whether the compose file is missing from disk.
    #[serde(default)]
    pub config_file_missing: bool,
    /// Creation timestamp.
    #[serde(default)]
    pub create_time: String,
    /// Containers belonging to this project. `None`/`null` briefly right
    /// after creation, before UGOS finishes materializing them.
    #[serde(default)]
    pub container_list: Option<Vec<ComposeProjectContainer>>,
    /// Application label, if the project was created from a template.
    #[serde(default)]
    pub application: String,
    /// Total container count (duplicate of `container_sum` in list responses).
    #[serde(default)]
    pub container_num: i64,
    /// Deployment progress percentage.
    #[serde(default)]
    pub progress: i64,
    /// Whether any image in the project has an available update.
    #[serde(default)]
    pub img_has_update: bool,
}

/// A single container within a [`ComposeProject`].
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ComposeProjectContainer {
    /// Container name (e.g. "re-test-web-1").
    #[serde(default)]
    pub container_name: String,
    /// Container ID.
    #[serde(default)]
    pub container_id: String,
    /// Image name (without tag).
    #[serde(default)]
    pub image_name: String,
    /// Image tag.
    #[serde(default)]
    pub version: String,
    /// Restart policy (e.g. "no").
    #[serde(default)]
    pub restart_policy: String,
}

/// Paginated compose project list response from `GetProjectListV3`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ComposeProjectPage {
    /// Total projects (unfiltered).
    #[serde(default)]
    pub original_total: i64,
    /// Projects on this page.
    #[serde(default)]
    pub list: Option<Vec<ComposeProject>>,
}

// ── Registry ────────────────────────────────────────────────────────

/// Registry mirror source from `ShowMirrorList`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Mirror {
    /// Mirror ID.
    pub id: i64,
    /// Display name.
    pub alias: String,
    /// Mirror URL.
    pub address: String,
    /// Whether this is Docker Hub.
    #[serde(default)]
    pub is_dockerhub: bool,
    /// Whether this mirror is active.
    #[serde(default)]
    pub status: bool,
}

/// Login for a registry source added with `AddMirrorSource`.
///
/// Mirrors the `userName` and `password` fields of the web UI's "add image
/// source" form. For GitHub Container Registry the password is a personal
/// access token with `read:packages`.
#[derive(Clone)]
pub struct RegistryCredentials {
    /// Registry user name.
    pub user_name: String,
    /// Registry password or access token.
    pub password: String,
}

impl std::fmt::Debug for RegistryCredentials {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RegistryCredentials")
            .field("user_name", &self.user_name)
            .field("password", &"[REDACTED]")
            .finish()
    }
}

// ── Live figures, logs ──────────────────────────────────────────────

/// One published port of a container, as the overview lists it.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PortMap {
    /// Port inside the container.
    #[serde(default)]
    pub container_port: String,
    /// Port on the NAS.
    #[serde(default)]
    pub nas_port: String,
    /// `tcp` or `udp`.
    #[serde(default)]
    pub port_type: String,
}

/// Live figures of a container from `ShowContainerDetailListV2`.
///
/// `ContainerListV2` carries no CPU and memory, this call does.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ContainerStats {
    /// Container ID.
    #[serde(default)]
    pub container_id: String,
    /// CPU use in percent.
    #[serde(default)]
    pub cpu_usage: f64,
    /// Memory in use, in bytes.
    #[serde(default)]
    pub mem_usage: u64,
    /// Memory of the NAS, in bytes.
    #[serde(default)]
    pub total_memory: u64,
    /// Bytes received.
    #[serde(default)]
    pub downstream_traffic: u64,
    /// Bytes sent.
    #[serde(default)]
    pub upstream_traffic: u64,
    /// `running`, `exited` and so on.
    #[serde(default)]
    pub status: String,
    /// The container is in a restart loop.
    #[serde(default)]
    pub restarting: bool,
    /// A newer image than the one in use exists.
    #[serde(default)]
    pub img_has_update: bool,
    /// The image is gone from the NAS.
    #[serde(default)]
    pub image_not_exist: bool,
    /// Addresses the published ports answer on.
    #[serde(default, rename = "nasIPs", deserialize_with = "null_vec_as_empty")]
    pub nas_ips: Vec<String>,
    /// Published ports.
    #[serde(default, deserialize_with = "null_vec_as_empty")]
    pub port_mapping: Vec<PortMap>,
}

/// What `ShowContainerLogs` answers with.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ContainerLog {
    /// The log, one string with line breaks.
    #[serde(default)]
    pub message: String,
    /// UGOS cut the log off at its limit.
    #[serde(default)]
    pub upper_limit: bool,
}

/// One entry of the Docker app's own log (who did what in the app).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OpLog {
    /// What was done.
    #[serde(default)]
    pub content: String,
    /// `YYYY-MM-DD HH:MM:SS`, NAS time.
    #[serde(default)]
    pub create_time: String,
    /// `1` info, `2` failure.
    #[serde(default)]
    pub level: i64,
    /// Who did it (`system` for the NAS itself).
    #[serde(default)]
    pub operator: String,
}

/// A page of the Docker app's log.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OpLogPage {
    /// The entries, newest first unless asked otherwise. UGOS sends `null`
    /// when nothing matches.
    #[serde(default)]
    pub logs: Option<Vec<OpLog>>,
    /// How many entries match in all.
    #[serde(default)]
    pub total: u64,
}

// ── Networks, updates ───────────────────────────────────────────────

/// A Docker network from `ShowLocalList`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Network {
    /// Network ID.
    #[serde(default)]
    pub network_id: String,
    /// Network name.
    #[serde(default)]
    pub network_name: String,
    /// `bridge`, `host`, `null`, `ipvlan` and so on.
    #[serde(default)]
    pub driver: String,
    /// IPv4 subnet, `--` when there is none.
    #[serde(default)]
    pub ipv4_subnet: String,
    /// IPv4 gateway, `--` when there is none.
    #[serde(default)]
    pub ipv4_gateway: String,
    /// IPv6 subnet, `--` when there is none.
    #[serde(default)]
    pub ipv6_subnet: String,
    /// IPv6 gateway, `--` when there is none.
    #[serde(default)]
    pub ipv6_gateway: String,
    /// IPv6 is switched on.
    #[serde(default)]
    pub ipv6_flag: bool,
    /// The network card an ipvlan or macvlan network sits on.
    #[serde(default)]
    pub network_card: String,
    /// The network card is gone.
    #[serde(default)]
    pub network_card_invalid: bool,
    /// IP masquerading is off.
    #[serde(default, rename = "disableIPMasquerade")]
    pub disable_ip_masquerade: bool,
    /// Creation time, Unix seconds.
    #[serde(default)]
    pub create: i64,
    /// Containers attached to it.
    #[serde(default, deserialize_with = "null_vec_as_empty")]
    pub container_names: Vec<String>,
}

/// A container with its membership of one network, from
/// `ShowLocalContainerAndNetwork`. The call lists every container on the NAS,
/// `flag` says whether it is attached to the network asked about.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NetworkMember {
    /// Container ID.
    #[serde(default)]
    pub container_id: String,
    /// Container name.
    #[serde(default)]
    pub container_name: String,
    /// Attached to the network.
    #[serde(default)]
    pub flag: bool,
    /// `Running`, `exited` and so on.
    #[serde(default)]
    pub running: String,
}

/// When and how often UGOS looks for newer images.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PlanSettings {
    /// Time of day, `HH:MM`.
    #[serde(default)]
    pub date: String,
    /// Days, as the web UI numbers them. What the numbers mean is not known
    /// beyond `1`, so they are passed through untouched.
    #[serde(default)]
    pub day: Vec<i64>,
    /// How the days are read (`2` on picard). Passed through untouched.
    #[serde(default)]
    pub plan_type: i64,
}

/// The image update settings of the Docker app.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct UpdateConfig {
    /// UGOS checks for updates on a schedule.
    #[serde(default)]
    pub is_plan: bool,
    /// The schedule.
    #[serde(default)]
    pub plan_settings: PlanSettings,
    /// UGOS shows a reminder when an update exists.
    #[serde(default)]
    pub update_reminder: bool,
}

impl Default for PlanSettings {
    fn default() -> Self {
        Self {
            date: "06:00".to_owned(),
            day: vec![1],
            plan_type: 2,
        }
    }
}

/// What `QueryAllContaners` says about one image: the containers made from it.
/// The call answers only for images that are in use.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImageUse {
    /// Image ID.
    #[serde(default)]
    pub image_id: String,
    /// Names of the containers that use it.
    #[serde(default, deserialize_with = "null_vec_as_empty")]
    pub names: Vec<String>,
}
