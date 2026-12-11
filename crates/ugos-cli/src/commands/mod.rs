//! Command dispatch — maps CLI actions to API calls and output.

pub mod access;
mod certificate;
mod clock;
mod dockerlog;
mod dockernet;
mod dockershell;
mod fileserver;
mod hw;
mod hw_power;
mod logcenter;
mod nas_storage;
mod net;
mod net_links;
mod policy;
mod recycle;
mod san;
mod secret;
mod share;
mod update;
mod user;
mod versions;
pub mod vmspec;

use std::io::Write;

use anyhow::{Context, Result, bail};
use ugos_client::UgosClient;
use ugos_client::api::docker::DockerApi;
use ugos_client::api::download::DownloadApi;
use ugos_client::api::files::FilesApi;
use ugos_client::api::kvm::KvmApi;
use ugos_client::api::snapshot::SnapshotApi;
use ugos_client::api::syslog::{LogFilter, SysLogApi};
use ugos_client::api::system::SystemApi;
use ugos_client::ops::dockerimport::Stage;
use ugos_client::ops::dockerview;
use ugos_client::ops::fileserver::Service;
use ugos_client::ops::hw::parse::unix_utc;
use ugos_client::types::docker::RegistryCredentials;
use ugos_client::types::snapshot::FolderType;

use crate::cli::{
    DockerAction, DownloadAction, FsAction, FsSnapshotAction, ImageAction, LogAction, LogArgs,
    NetworkAction, OutputFormat, OvaAction, PassthroughAction, Resource, SnapshotAction,
    StorageAction, SystemAction, UsbAction, VmAction, VncAction,
};
use crate::output;

/// Dispatch a parsed CLI command.
///
/// # Errors
///
/// Returns an error on API or output failure.
pub async fn run(
    client: &UgosClient,
    resource: &Resource,
    fmt: OutputFormat,
    w: &mut impl Write,
) -> Result<()> {
    match resource {
        Resource::Vm { action } => vm(client, action, fmt, w).await,
        Resource::Network { action } => network(client, action, fmt, w).await,
        Resource::Storage { action } => storage(client, action, fmt, w).await,
        Resource::Image { action } => image(client, action, fmt, w).await,
        Resource::Usb { action } => usb(client, action, fmt, w).await,
        Resource::Vnc { action } => vnc(client, action, fmt, w).await,
        Resource::Ova { action } => ova(client, action, fmt, w).await,
        Resource::Docker { action } => docker(client, action, fmt, w).await,
        Resource::Log(args) => syslog(client, args, fmt, w).await,
        Resource::User { action } => user::user(client, action, fmt, w).await,
        Resource::Group { action } => user::group(client, action, fmt, w).await,
        Resource::Hw { action } => hw::hw(client, action, fmt, w).await,
        Resource::Time { action } => clock::time_cmd(client, action, fmt, w).await,
        Resource::Lang { action } => clock::lang_cmd(client, action, fmt, w).await,
        Resource::Terminal { action } => clock::terminal_cmd(client, action, fmt, w).await,
        Resource::Net { action } => net::net(client, action, fmt, w).await,
        Resource::Pool { action } => nas_storage::pool(client, action, fmt, w).await,
        Resource::Volume { action } => nas_storage::volume(client, action, fmt, w).await,
        Resource::Disk { action } => nas_storage::disk(client, action, fmt, w).await,
        Resource::Info => info(client, fmt, w).await,
        Resource::Overview => overview(client, fmt, w).await,
        Resource::Passthrough { action } => passthrough(client, action, fmt, w).await,
        Resource::System { action } => system(client, action, fmt, w).await,
        Resource::Download { action } => download(client, action, fmt, w).await,
        Resource::Fs { action } => fs(client, action, fmt, w).await,
        Resource::Snapshot { action } => fs_snapshot(client, action, fmt, w).await,
        Resource::Share { action } => share::share(client, action, fmt, w).await,
        Resource::Smb { action } => fileserver::smb(client, action, fmt, w).await,
        Resource::Ftp { action } => fileserver::service(client, Service::Ftp, action, fmt, w).await,
        Resource::Nfs { action } => fileserver::service(client, Service::Nfs, action, fmt, w).await,
        Resource::Webdav { action } => {
            fileserver::service(client, Service::Webdav, action, fmt, w).await
        }
        Resource::Logcenter { action } => logcenter::logcenter(client, action, fmt, w).await,
        Resource::Version { action } => versions::version(client, action, fmt, w).await,
        Resource::Recycle { action } => recycle::recycle(client, action, fmt, w).await,
        Resource::San { action } => san::san(client, action, fmt, w).await,
        Resource::Certificate { action } => certificate::run(client, action, fmt, w).await,
        Resource::Update { action } => update::update(client, action, fmt, w).await,
        Resource::Backup { action } => update::backup(client, action, fmt, w).await,
        Resource::Index { action } => update::index(client, action, fmt, w).await,
        Resource::Rsync { action } => fileserver::rsync(client, action, fmt, w).await,
        // Handled in `main` before any connection is made.
        Resource::Skill(_) => Ok(()),
    }
}

/// Filesystem snapshots of shares and home folders.
async fn fs_snapshot(
    client: &UgosClient,
    action: &FsSnapshotAction,
    fmt: OutputFormat,
    w: &mut impl Write,
) -> Result<()> {
    match action {
        FsSnapshotAction::Folders => {
            let mut all = Vec::new();
            for kind in [FolderType::Home, FolderType::Share] {
                all.extend(client.fs_snapshot_folders(kind).await?.folders);
            }
            match fmt {
                OutputFormat::Table => {
                    let rows: Vec<output::SnapshotFolderRow> = all.iter().map(Into::into).collect();
                    output::print_list(w, &rows, fmt)?;
                }
                OutputFormat::Json => output::print_json(w, &all)?,
            }
        }
        FsSnapshotAction::List { folder } => {
            let (id, kind) = client.fs_snapshot_folder_by_name(folder).await?;
            let list = client.fs_snapshot_list(id, kind).await?;
            match fmt {
                OutputFormat::Table => {
                    let rows: Vec<output::FsSnapshotRow> =
                        list.list.iter().map(Into::into).collect();
                    output::print_list(w, &rows, fmt)?;
                }
                OutputFormat::Json => output::print_json(w, &list.list)?,
            }
        }
        FsSnapshotAction::Create { folder, desc, lock } => {
            let (id, kind) = client.fs_snapshot_folder_by_name(folder).await?;
            client.fs_snapshot_create(id, kind, desc, *lock).await?;
            writeln!(w, "Snapshot of '{folder}' created")?;
        }
        FsSnapshotAction::Edit {
            folder,
            id,
            desc,
            lock,
        } => {
            let (folder_id, kind) = client.fs_snapshot_folder_by_name(folder).await?;
            client
                .fs_snapshot_edit(folder_id, kind, *id, desc, *lock)
                .await?;
            writeln!(w, "Snapshot {id} updated")?;
        }
        FsSnapshotAction::Rm { folder, ids } => {
            if ids.is_empty() {
                bail!("no snapshot ids given");
            }
            let (folder_id, kind) = client.fs_snapshot_folder_by_name(folder).await?;
            client.fs_snapshot_delete(folder_id, kind, ids).await?;
            writeln!(w, "Deleted {} snapshot(s)", ids.len())?;
        }
        FsSnapshotAction::Clone {
            folder,
            id,
            new_name,
        } => {
            let (folder_id, kind) = client.fs_snapshot_folder_by_name(folder).await?;
            client
                .fs_snapshot_clone(folder_id, kind, *id, new_name)
                .await?;
            writeln!(w, "Snapshot {id} cloned to '{new_name}'")?;
        }
    }
    Ok(())
}

async fn fs(
    client: &UgosClient,
    action: &FsAction,
    fmt: OutputFormat,
    w: &mut impl Write,
) -> Result<()> {
    match action {
        FsAction::Ls { path } => {
            let entries = client.fs_list(path).await?;
            match fmt {
                OutputFormat::Table => {
                    let rows: Vec<output::FileRow> = entries.iter().map(Into::into).collect();
                    output::print_list(w, &rows, fmt)?;
                }
                OutputFormat::Json => output::print_json(w, &entries)?,
            }
        }
        FsAction::Volumes => {
            let vols = client.fs_volumes().await?;
            match fmt {
                OutputFormat::Table => {
                    let rows: Vec<output::VolumeRow> = vols.iter().map(Into::into).collect();
                    output::print_list(w, &rows, fmt)?;
                }
                OutputFormat::Json => output::print_json(w, &vols)?,
            }
        }
        FsAction::Mkdir { path } => {
            client.fs_mkdir(path).await?;
            output::print_success(w, &format!("Created {path}"), fmt)?;
        }
        FsAction::Rm { paths, forever } => {
            client.fs_remove(paths, *forever).await?;
            let where_to = if *forever {
                "permanently"
            } else {
                "to the recycle bin"
            };
            output::print_success(
                w,
                &format!("Deleted {} entries {where_to}", paths.len()),
                fmt,
            )?;
        }
        FsAction::Get { remote, local } => {
            let dest = local
                .clone()
                .unwrap_or_else(|| remote.rsplit('/').next().unwrap_or("download").to_owned());
            let quiet = matches!(fmt, OutputFormat::Json);
            let progress = move |written: u64| {
                if !quiet {
                    let mut err = std::io::stderr();
                    let _ = write!(err, "\rreceived {} MiB", written / 1_048_576);
                    let _ = err.flush();
                }
            };
            let bytes = client
                .fs_download(remote, std::path::Path::new(&dest), &progress)
                .await?;
            if !quiet {
                let _ = writeln!(std::io::stderr());
            }
            output::print_success(w, &format!("Wrote {dest} ({bytes} bytes)"), fmt)?;
        }
        FsAction::Put { local, remote_dir } => {
            let quiet = matches!(fmt, OutputFormat::Json);
            let progress = move |sent: u64, total: u64| {
                if !quiet {
                    let mut err = std::io::stderr();
                    let _ = write!(
                        err,
                        "\rsent {} of {} MiB",
                        sent / 1_048_576,
                        total / 1_048_576
                    );
                    let _ = err.flush();
                }
            };
            let placed = client
                .fs_upload_with_progress(std::path::Path::new(local), remote_dir, &progress)
                .await?;
            if !quiet {
                let _ = writeln!(std::io::stderr());
            }
            output::print_success(w, &format!("Uploaded to {placed}"), fmt)?;
        }
        FsAction::Mv { path, new_name } => {
            client.fs_rename(path, new_name).await?;
            output::print_success(w, &format!("Renamed to {new_name}"), fmt)?;
        }
    }
    Ok(())
}

async fn download(
    client: &UgosClient,
    action: &DownloadAction,
    fmt: OutputFormat,
    w: &mut impl Write,
) -> Result<()> {
    match action {
        DownloadAction::List => {
            let mut tasks = client.download_list().await?;
            tasks.extend(client.download_completed().await?);
            match fmt {
                OutputFormat::Table => {
                    let rows: Vec<output::DownloadRow> = tasks.iter().map(Into::into).collect();
                    output::print_list(w, &rows, fmt)?;
                }
                OutputFormat::Json => output::print_json(w, &tasks)?,
            }
        }
        DownloadAction::Add { url, dir, .. } => {
            if let Some(url) = url {
                client.download_add(url, dir.as_deref()).await?;
                output::print_success(w, &format!("Queued {url}"), fmt)?;
            } else {
                let mut line = String::new();
                let _ = std::io::stdin().read_line(&mut line)?;
                let url = line.trim_end_matches(['\r', '\n']);
                if url.is_empty() {
                    bail!("--url-stdin requires a URL");
                }
                // A NAS error message can quote the submitted URL.
                client
                    .download_add(url, dir.as_deref())
                    .await
                    .map_err(|_| anyhow::anyhow!("UGOS did not confirm the download"))?;
                output::print_success(w, "Download queued", fmt)?;
            }
        }
        DownloadAction::Check { url } => {
            let status = client.download_check(url).await?;
            let msg = if status == 0 {
                format!("{url} can be downloaded")
            } else {
                format!("{url} was rejected (status {status})")
            };
            output::print_success(w, &msg, fmt)?;
        }
        DownloadAction::Rm {
            id,
            delete_file,
            running,
        } => {
            client.download_remove(id, *delete_file, *running).await?;
            output::print_success(w, &format!("Removed task {id}"), fmt)?;
        }
        DownloadAction::Status => {
            let path = client.download_path().await?;
            let speed = client.download_speed().await?;
            match fmt {
                OutputFormat::Table => {
                    let rows = output::download_status_rows(&path, &speed);
                    output::print_list(w, &rows, fmt)?;
                }
                OutputFormat::Json => {
                    output::print_json(w, &serde_json::json!({"path": path, "speed": speed}))?;
                }
            }
        }
    }
    Ok(())
}

async fn system(
    client: &UgosClient,
    action: &SystemAction,
    fmt: OutputFormat,
    w: &mut impl Write,
) -> Result<()> {
    match action {
        SystemAction::Info => {
            let info = client.machine_info().await?;
            match fmt {
                OutputFormat::Table => {
                    let rows = output::machine_info_rows(&info);
                    output::print_list(w, &rows, fmt)?;
                }
                OutputFormat::Json => output::print_json(w, &info)?,
            }
        }
        SystemAction::Stat => {
            let stats = client.system_stats().await?;
            match fmt {
                OutputFormat::Table => {
                    let rows = output::system_stat_rows(&stats);
                    output::print_list(w, &rows, fmt)?;
                }
                OutputFormat::Json => output::print_json(w, &stats)?,
            }
        }
        SystemAction::Processes { limit } => {
            let procs = client.processes().await?;
            match fmt {
                OutputFormat::Table => {
                    let rows = output::process_rows(&procs, *limit);
                    output::print_list(w, &rows, fmt)?;
                }
                OutputFormat::Json => output::print_json(w, &procs)?,
            }
        }
        SystemAction::Services => {
            let svcs = client.services().await?;
            match fmt {
                OutputFormat::Table => {
                    let rows = output::service_rows(&svcs);
                    output::print_list(w, &rows, fmt)?;
                }
                OutputFormat::Json => output::print_json(w, &svcs)?,
            }
        }
        SystemAction::About => update::about_cmd(client, fmt, w).await?,
        SystemAction::Ports => update::ports_cmd(client, fmt, w).await?,
        SystemAction::Reboot { force } => update::power_cmd(client, false, *force, w).await?,
        SystemAction::Poweroff { force } => update::power_cmd(client, true, *force, w).await?,
        SystemAction::Hostname { name } => {
            clock::hostname(client, name.as_deref(), fmt, w).await?;
        }
        SystemAction::Finder {
            improvement,
            web_find,
        } => {
            clock::finder_cmd(client, *improvement, *web_find, fmt, w).await?;
        }
    }
    Ok(())
}

async fn syslog(
    client: &UgosClient,
    args: &LogArgs,
    fmt: OutputFormat,
    w: &mut impl Write,
) -> Result<()> {
    let filter = LogFilter {
        module: args.module.as_deref(),
        level: args.level.as_deref(),
        operator: args.operator.as_deref(),
        keyword: args.keyword.as_deref(),
        page: args.page,
        size: args.size,
        transfer: args.transfer,
        from: args.from.as_deref().map(unix_utc).transpose()?,
        to: args.to.as_deref().map(unix_utc).transpose()?,
        ascending: args.oldest_first,
    };
    let page = client.syslog(&filter).await?;
    match fmt {
        OutputFormat::Table => {
            let rows: Vec<output::SysLogRow> = page.entries().iter().map(Into::into).collect();
            output::print_list(w, &rows, fmt)?;
        }
        OutputFormat::Json => output::print_json(w, &page)?,
    }
    Ok(())
}

async fn overview(client: &UgosClient, fmt: OutputFormat, w: &mut impl Write) -> Result<()> {
    let ov = client.overview().await?;
    match fmt {
        OutputFormat::Table => {
            let rows = output::overview_rows(&ov);
            output::print_list(w, &rows, fmt)?;
        }
        OutputFormat::Json => output::print_json(w, &ov)?,
    }
    Ok(())
}

async fn passthrough(
    client: &UgosClient,
    action: &PassthroughAction,
    fmt: OutputFormat,
    w: &mut impl Write,
) -> Result<()> {
    match action {
        PassthroughAction::List => {
            let devices = client.passthrough_devices().await?;
            output::print_json(w, &devices)?;
            let _ = fmt;
        }
    }
    Ok(())
}

async fn vm(
    client: &UgosClient,
    action: &VmAction,
    fmt: OutputFormat,
    w: &mut impl Write,
) -> Result<()> {
    match action {
        VmAction::List => {
            let vms = client.vm_list().await?;
            let rows: Vec<output::VmRow> = vms.iter().map(Into::into).collect();
            output::print_list(w, &rows, fmt)?;
        }
        VmAction::Show { name } => {
            let detail = client.vm_show(name).await?;
            match fmt {
                OutputFormat::Table => {
                    let rows = output::vm_detail_rows(&detail);
                    output::print_list(w, &rows, fmt)?;
                }
                OutputFormat::Json => {
                    output::print_json(w, &detail)?;
                }
            }
        }
        VmAction::Start { name } => {
            client.vm_start(name).await?;
            output::print_success(w, &format!("Started {name}"), fmt)?;
        }
        VmAction::Stop { name, force } => {
            client.vm_stop(name, *force).await?;
            output::print_success(w, &format!("Stopped {name}"), fmt)?;
        }
        VmAction::Reboot { name, force } => {
            client.vm_reboot(name, *force).await?;
            output::print_success(w, &format!("Rebooted {name}"), fmt)?;
        }
        VmAction::Delete { name } => {
            client.vm_delete(name).await?;
            output::print_success(w, &format!("Deleted {name}"), fmt)?;
        }
        VmAction::Create(args) => {
            let spec = vmspec::build(args)?;
            if args.dry_run {
                output::print_json(w, &spec)?;
            } else {
                let uuid = client.vm_create(&spec).await?;
                let msg = if uuid.is_empty() {
                    format!("Created VM {}", args.name)
                } else {
                    format!("Created VM {} ({uuid})", args.name)
                };
                output::print_success(w, &msg, fmt)?;
            }
        }
        VmAction::Update(args) => {
            let current = client.vm_show(&args.name).await?;
            let spec = vmspec::update(&current, args)?;
            if args.dry_run {
                output::print_json(w, &spec)?;
            } else {
                client.vm_update(&spec).await?;
                output::print_success(
                    w,
                    &format!("Updated VM {}", spec.virtual_machine_display_name),
                    fmt,
                )?;
            }
        }
        VmAction::Snapshot { action } => snapshot(client, action, fmt, w).await?,
        VmAction::Log { action } => log(client, action, fmt, w).await?,
    }
    Ok(())
}

async fn snapshot(
    client: &UgosClient,
    action: &SnapshotAction,
    fmt: OutputFormat,
    w: &mut impl Write,
) -> Result<()> {
    match action {
        SnapshotAction::List { vm } => {
            let snaps = client.snapshot_list(vm).await?;
            let rows: Vec<output::SnapshotRow> = snaps.iter().map(Into::into).collect();
            output::print_list(w, &rows, fmt)?;
        }
        SnapshotAction::Create { vm } => {
            let name = client.snapshot_create(vm).await?;
            output::print_success(w, &format!("Created snapshot {name}"), fmt)?;
        }
        SnapshotAction::Delete { vm, name } => {
            client.snapshot_delete(vm, name).await?;
            output::print_success(w, &format!("Deleted snapshot {name}"), fmt)?;
        }
        SnapshotAction::Revert {
            vm,
            name,
            snapshot_first,
        } => {
            client.snapshot_revert(vm, name, *snapshot_first).await?;
            output::print_success(w, &format!("Reverted to snapshot {name}"), fmt)?;
        }
        SnapshotAction::Describe {
            vm,
            name,
            description,
        } => {
            client.snapshot_describe(vm, name, description).await?;
            output::print_success(w, &format!("Described snapshot {name}"), fmt)?;
        }
    }
    Ok(())
}

async fn network(
    client: &UgosClient,
    action: &NetworkAction,
    fmt: OutputFormat,
    w: &mut impl Write,
) -> Result<()> {
    match action {
        NetworkAction::List => {
            let nets = client.network_list().await?;
            let rows: Vec<output::NetworkRow> = nets.iter().map(Into::into).collect();
            output::print_list(w, &rows, fmt)?;
        }
        NetworkAction::Show { name } => {
            let detail = client.network_show(name).await?;
            match fmt {
                OutputFormat::Table => {
                    let rows = output::net_detail_rows(&detail);
                    output::print_list(w, &rows, fmt)?;
                }
                OutputFormat::Json => {
                    output::print_json(w, &detail)?;
                }
            }
        }
        NetworkAction::Create {
            name,
            net_type,
            interface,
        } => {
            let net = ugos_client::types::kvm::NetworkDetail {
                network_uuid: String::new(),
                network_name: name.clone(),
                network_type: net_type.clone(),
                network_mode: net_type.clone(),
                mapping_network: interface.clone(),
                ..Default::default()
            };
            client.network_create(&net).await?;
            output::print_success(w, &format!("Created network {name}"), fmt)?;
        }
        NetworkAction::Update { name, interface } => {
            let mut net = client.network_show(name).await?;
            if let Some(iface) = interface {
                net.mapping_network = iface.clone();
            }
            client.network_update(&net).await?;
            output::print_success(w, &format!("Updated network {name}"), fmt)?;
        }
        NetworkAction::Delete { name } => {
            client.network_delete(name).await?;
            output::print_success(w, &format!("Deleted network {name}"), fmt)?;
        }
    }
    Ok(())
}

async fn storage(
    client: &UgosClient,
    action: &StorageAction,
    fmt: OutputFormat,
    w: &mut impl Write,
) -> Result<()> {
    match action {
        StorageAction::List => {
            let vols = client.storage_list().await?;
            let rows: Vec<output::StorageRow> = vols.iter().map(Into::into).collect();
            output::print_list(w, &rows, fmt)?;
        }
        StorageAction::Usage { name, uuid } => {
            let vms = client.storage_check_usage(name, uuid).await?;
            if vms.is_empty() {
                output::print_success(w, "No VMs using this storage", fmt)?;
            } else {
                output::print_success(w, &format!("VMs using storage: {}", vms.join(", ")), fmt)?;
            }
        }
        StorageAction::Add { name, uuid } => {
            client.storage_add(name, uuid).await?;
            output::print_success(w, &format!("Added storage {name}"), fmt)?;
        }
        StorageAction::Df => {
            let usage = client.storage_usage_list().await?;
            match fmt {
                OutputFormat::Table => {
                    let rows = output::storage_usage_rows(&usage);
                    output::print_list(w, &rows, fmt)?;
                }
                OutputFormat::Json => output::print_json(w, &usage)?,
            }
        }
        StorageAction::Delete { name, uuid } => {
            client.storage_delete(name, uuid).await?;
            output::print_success(w, &format!("Deleted storage {name}"), fmt)?;
        }
    }
    Ok(())
}

async fn image(
    client: &UgosClient,
    action: &ImageAction,
    fmt: OutputFormat,
    w: &mut impl Write,
) -> Result<()> {
    match action {
        ImageAction::List => {
            let imgs = client.image_list().await?;
            let rows: Vec<output::ImageRow> = imgs.iter().map(Into::into).collect();
            output::print_list(w, &rows, fmt)?;
        }
        ImageAction::Delete {
            file_name,
            image_name,
        } => {
            client.image_delete(file_name, image_name).await?;
            output::print_success(w, &format!("Deleted image {image_name}"), fmt)?;
        }
        ImageAction::Register { path, name } => {
            let image_name = name.clone().unwrap_or_else(|| default_iso_name(path));
            let file_name = path.rsplit('/').next().unwrap_or(path).to_owned();
            client.image_register(path, &image_name, &file_name).await?;
            output::print_success(w, &format!("Registered {image_name}"), fmt)?;
        }
        ImageAction::Upload { source, name } => {
            let iso_name = name.clone().unwrap_or_else(|| default_iso_name(source));
            // Progress goes to stderr so that piping `-o json` stays clean.
            let quiet = matches!(fmt, OutputFormat::Json);
            let progress = move |done: usize, total: usize| {
                if quiet {
                    return;
                }
                let mut err = std::io::stderr();
                let _ = if total == 0 {
                    write!(err, "\rdownloading {} MiB", done / 1_048_576)
                } else {
                    write!(err, "\ruploading chunk {done}/{total}   ")
                };
                let _ = err.flush();
            };

            let file_name = if source.starts_with("http://") || source.starts_with("https://") {
                client.image_upload_url(source, &iso_name, &progress).await
            } else {
                client
                    .image_upload(std::path::Path::new(source), &iso_name, &progress)
                    .await
            }?;
            if !quiet {
                let mut err = std::io::stderr();
                let _ = writeln!(err);
            }
            output::print_success(w, &format!("Uploaded {iso_name} ({file_name})"), fmt)?;
        }
        ImageAction::Usage { name } => {
            let vms = client.image_check_usage(name).await?;
            if vms.is_empty() {
                output::print_success(w, "No VMs using this image", fmt)?;
            } else {
                output::print_success(w, &format!("VMs using image: {}", vms.join(", ")), fmt)?;
            }
        }
    }
    Ok(())
}

async fn usb(
    client: &UgosClient,
    action: &UsbAction,
    fmt: OutputFormat,
    w: &mut impl Write,
) -> Result<()> {
    match action {
        UsbAction::List { vm } => {
            let devs = client.usb_list(vm).await?;
            let rows: Vec<output::UsbRow> = devs.iter().map(Into::into).collect();
            output::print_list(w, &rows, fmt)?;
        }
    }
    Ok(())
}

async fn vnc(
    client: &UgosClient,
    action: &VncAction,
    fmt: OutputFormat,
    w: &mut impl Write,
) -> Result<()> {
    match action {
        VncAction::List { vm } => {
            let links = client.vnc_list(vm).await?;
            let rows: Vec<output::VncRow> = links.iter().map(Into::into).collect();
            output::print_list(w, &rows, fmt)?;
        }
        VncAction::Generate { vm, source_url } => {
            let link = client.vnc_generate(vm, source_url).await?;
            output::print_success(w, &format!("VNC link: {link}"), fmt)?;
        }
    }
    Ok(())
}

async fn log(
    client: &UgosClient,
    action: &LogAction,
    fmt: OutputFormat,
    w: &mut impl Write,
) -> Result<()> {
    match action {
        LogAction::List { page, page_size } => {
            let result = client.log_search(*page, *page_size).await?;
            let rows: Vec<output::LogRow> = result.list.iter().map(Into::into).collect();
            output::print_list(w, &rows, fmt)?;
        }
        LogAction::Operators => {
            let ops = client.log_operators().await?;
            output::print_success(w, &format!("Operators: {}", ops.join(", ")), fmt)?;
        }
    }
    Ok(())
}

async fn ova(
    client: &UgosClient,
    action: &OvaAction,
    fmt: OutputFormat,
    w: &mut impl Write,
) -> Result<()> {
    match action {
        OvaAction::Export {
            vm,
            storage_name,
            storage_uuid,
            ova_path,
        } => {
            client
                .ova_export(vm, storage_name, storage_uuid, ova_path)
                .await?;
            output::print_success(w, &format!("Exported {vm} to {ova_path}"), fmt)?;
        }
        OvaAction::Parse { ova_path } => {
            let detail = client.ova_parse(ova_path).await?;
            match fmt {
                OutputFormat::Table => {
                    let rows = output::vm_detail_rows(&detail);
                    output::print_list(w, &rows, fmt)?;
                }
                OutputFormat::Json => {
                    output::print_json(w, &detail)?;
                }
            }
        }
    }
    Ok(())
}

#[allow(clippy::too_many_lines)]
async fn docker(
    client: &UgosClient,
    action: &DockerAction,
    fmt: OutputFormat,
    w: &mut impl Write,
) -> Result<()> {
    match action {
        DockerAction::Overview => {
            let ov = client.docker_overview().await?;
            match fmt {
                OutputFormat::Table => {
                    let rows = vec![
                        output::HostInfoRow {
                            field: "Containers".into(),
                            value: format!(
                                "{} ({} running)",
                                ov.container_count, ov.run_container_count
                            ),
                        },
                        output::HostInfoRow {
                            field: "Images".into(),
                            value: ov.image_count.to_string(),
                        },
                        output::HostInfoRow {
                            field: "CPU".into(),
                            value: format!(
                                "{}% (containers: {}%)",
                                ov.cpu_used, ov.container_cpu_used
                            ),
                        },
                        output::HostInfoRow {
                            field: "Memory".into(),
                            value: format!(
                                "{} / {}",
                                output::format_gib(ov.memory_used),
                                output::format_gib(ov.total_memory)
                            ),
                        },
                        output::HostInfoRow {
                            field: "Engine".into(),
                            value: if ov.status { "running" } else { "stopped" }.into(),
                        },
                    ];
                    output::print_list(w, &rows, fmt)?;
                }
                OutputFormat::Json => {
                    output::print_json(w, &ov)?;
                }
            }
        }
        DockerAction::Status => {
            let status = client.docker_engine_status().await?;
            output::print_success(w, &format!("Docker engine: {status}"), fmt)?;
        }
        DockerAction::Ps { page, page_size } => {
            let views = dockerview::containers(client, *page, *page_size).await?;
            let rows: Vec<output::docker::ContainerRow> = views.iter().map(Into::into).collect();
            output::print_list(w, &rows, fmt)?;
        }
        DockerAction::Start { id } => {
            client.container_start(id).await?;
            output::print_success(w, &format!("Started {id}"), fmt)?;
        }
        DockerAction::Show { id } => {
            let detail = client.container_show(id).await?;
            output::print_json(w, &detail)?;
        }
        DockerAction::Create {
            name,
            image,
            port,
            env,
            volume,
            restart,
            network,
            privileged,
            memory,
            cpus,
        } => {
            let spec = build_container_spec(
                name,
                image,
                port,
                env,
                volume,
                restart,
                network,
                *privileged,
                memory.as_ref(),
                cpus.as_ref(),
            )?;
            client.container_create(&spec).await?;
            output::print_success(w, &format!("Created container {name}"), fmt)?;
        }
        DockerAction::Stop { id } => {
            client.container_stop(id).await?;
            output::print_success(w, &format!("Stopped {id}"), fmt)?;
        }
        DockerAction::Restart { id } => {
            client.container_restart(id).await?;
            output::print_success(w, &format!("Restarted {id}"), fmt)?;
        }
        DockerAction::Kill { id } => {
            client.container_kill(id).await?;
            output::print_success(w, &format!("Killed {id}"), fmt)?;
        }
        DockerAction::Rm { id } => {
            client.container_remove(id).await?;
            output::print_success(w, &format!("Removed {id}"), fmt)?;
        }
        DockerAction::Images { page, page_size } => {
            let views = ugos_client::ops::dockerimages::images(client, *page, *page_size).await?;
            let rows: Vec<output::docker::LocalImageRow> = views.iter().map(Into::into).collect();
            output::print_list(w, &rows, fmt)?;
        }
        DockerAction::Search { name } => {
            let images = client.docker_image_search(name, 1, 20).await?;
            let rows: Vec<output::DockerImageRow> = images.iter().map(Into::into).collect();
            output::print_list(w, &rows, fmt)?;
        }
        DockerAction::Pull { image, tag } => {
            client.docker_image_download(image, tag).await?;
            output::print_success(w, &format!("Pulling {image}:{tag}"), fmt)?;
        }
        DockerAction::Rmi { id } => {
            let image = ugos_client::ops::dockerimages::remove(client, id).await?;
            output::print_success(
                w,
                &format!(
                    "Deleted image {}:{} ({})",
                    image.image_name, image.image_version, image.image_id
                ),
                fmt,
            )?;
        }
        DockerAction::Export { id, path } => {
            client.docker_image_export(id, path).await?;
            output::print_success(w, &format!("Exporting image {id} to {path}"), fmt)?;
        }
        DockerAction::LoadUrl { url } => {
            client.docker_image_load_url(url).await?;
            output::print_success(w, &format!("Loading image from {url}"), fmt)?;
        }
        DockerAction::LoadPath { path } => {
            client.docker_image_load_path(path).await?;
            output::print_success(w, &format!("Loading image from {path}"), fmt)?;
        }
        DockerAction::Mirrors => {
            let mirrors = client.mirror_list().await?;
            let rows: Vec<output::MirrorRow> = mirrors.iter().map(Into::into).collect();
            output::print_list(w, &rows, fmt)?;
        }
        DockerAction::Import {
            image,
            platform,
            dir,
            keep,
            wait,
            registry_user,
            registry_password_stdin,
        } => {
            let login =
                registry_login(registry_user.as_deref(), *registry_password_stdin)?.map(|c| {
                    ugos_client::registry::RegistryLogin {
                        user: c.user_name,
                        password: c.password,
                    }
                });
            let request = ugos_client::ops::dockerimport::ImportRequest {
                image: image.clone(),
                platform: platform.clone(),
                nas_dir: dir.clone(),
                keep: *keep,
                login,
                wait: std::time::Duration::from_secs(*wait),
            };
            let quiet = matches!(fmt, OutputFormat::Json);
            let progress = move |stage: Stage, done: u64, total: u64| {
                if quiet {
                    return;
                }
                let mut err = std::io::stderr();
                let _ = match stage {
                    Stage::Fetch => write!(
                        err,
                        "\rfetched {} of {} MiB  ",
                        done / 1_048_576,
                        total / 1_048_576
                    ),
                    Stage::Upload => write!(
                        err,
                        "\ruploaded {} of {} MiB ",
                        done / 1_048_576,
                        total / 1_048_576
                    ),
                    Stage::Load => write!(err, "\rloading, {done} of at most {total} s   "),
                };
                let _ = err.flush();
            };
            let report = ugos_client::ops::dockerimport::import(client, &request, &progress).await;
            if !quiet {
                let _ = writeln!(std::io::stderr());
            }
            let report = report?;
            if matches!(fmt, OutputFormat::Json) {
                output::print_json(w, &report)?;
            } else {
                let name = report.tag.as_deref().unwrap_or(&report.image_id);
                let message = if report.already_present {
                    format!("{name} ({}) is already on the NAS", report.platform)
                } else {
                    let kept = report
                        .kept_archive
                        .as_deref()
                        .map_or_else(String::new, |p| format!(", archive kept at {p}"));
                    format!(
                        "Imported {name} ({}, {} MiB){kept}",
                        report.platform,
                        report.archive_bytes / 1_048_576
                    )
                };
                output::print_success(w, &message, fmt)?;
            }
        }
        DockerAction::MirrorAdd {
            alias,
            address,
            registry_user,
            registry_password_stdin,
        } => {
            let credentials = registry_login(registry_user.as_deref(), *registry_password_stdin)?;
            client
                .mirror_add(alias, address, credentials.as_ref())
                .await?;
            output::print_success(w, &format!("Added mirror {alias}"), fmt)?;
        }
        DockerAction::MirrorDelete { id } => {
            client.mirror_delete(*id).await?;
            output::print_success(w, &format!("Deleted mirror {id}"), fmt)?;
        }
        DockerAction::MirrorSwitch { id } => {
            client.mirror_switch(*id).await?;
            output::print_success(w, &format!("Switched to mirror {id}"), fmt)?;
        }
        DockerAction::Logs {
            id,
            lines,
            follow: false,
        } => {
            let (text, cut) = dockerview::container_log(client, id, *lines).await?;
            dockerlog::container_log_out(w, &text, cut, fmt)?;
        }
        DockerAction::Logs { follow: true, .. } | DockerAction::ProjectLogs { .. } => {
            dockerlog::stream_logs(client, action, fmt, w).await?;
        }
        DockerAction::NetworkLs
        | DockerAction::NetworkShow { .. }
        | DockerAction::NetworkCheck
        | DockerAction::Updates
        | DockerAction::UpdatesSet { .. } => dockernet::run(client, action, fmt, w).await?,
        DockerAction::TerminalLs { .. }
        | DockerAction::TerminalRm { .. }
        | DockerAction::Exec { .. }
        | DockerAction::Shell { .. } => dockershell::run(client, action, fmt, w).await?,
        DockerAction::Oplog { .. } => dockerlog::docker_oplog(client, action, fmt, w).await?,
        DockerAction::Clone { id, name } => {
            client.container_clone(id, name).await?;
            output::print_success(w, &format!("Cloned {id} as {name}"), fmt)?;
        }
        DockerAction::Batch { action, ids } => {
            client.container_batch(ids, action).await?;
            output::print_success(w, &format!("{action} {} containers", ids.len()), fmt)?;
        }
        DockerAction::Compose { project } => {
            let data = client.compose_containers(project).await?;
            output::print_json(w, &data)?;
        }
        DockerAction::ProjectLs => {
            let projects = client.project_list().await?;
            let rows: Vec<output::ComposeProjectRow> = projects.iter().map(Into::into).collect();
            output::print_list(w, &rows, fmt)?;
        }
        DockerAction::ProjectShow { name } => {
            let project = client.project_show(name).await?;
            output::print_json(w, &project)?;
        }
        DockerAction::ProjectCreate {
            name,
            file,
            path,
            run,
        } => {
            let content = std::fs::read_to_string(file)
                .map_err(|e| anyhow::anyhow!("reading {file}: {e}"))?;
            let path = if let Some(p) = path {
                p.clone()
            } else {
                let shared = client.project_shared_folder().await?;
                format!("{}/{name}", shared.trim_end_matches('/'))
            };
            client.project_create(name, &path, &content, *run).await?;
            output::print_success(w, &format!("Created project {name} at {path}"), fmt)?;
            dockernet::warn_project(client, name).await;
        }
        DockerAction::ProjectUpdate { name, file, pull } => {
            let content = std::fs::read_to_string(file)
                .map_err(|e| anyhow::anyhow!("reading {file}: {e}"))?;
            client.project_update(name, &content, *pull).await?;
            output::print_success(w, &format!("Updated project {name}"), fmt)?;
            dockernet::warn_project(client, name).await;
        }
        DockerAction::ProjectStart { name } => {
            client.project_start(name).await?;
            output::print_success(w, &format!("Started project {name}"), fmt)?;
            dockernet::warn_project(client, name).await;
        }
        DockerAction::ProjectStop { name } => {
            client.project_stop(name).await?;
            output::print_success(w, &format!("Stopped project {name}"), fmt)?;
        }
        DockerAction::ProjectRestart { name } => {
            client.project_restart(name).await?;
            output::print_success(w, &format!("Restarted project {name}"), fmt)?;
        }
        DockerAction::ProjectRm { name, del_images } => {
            client.project_remove(name, *del_images).await?;
            output::print_success(w, &format!("Removed project {name}"), fmt)?;
        }
        DockerAction::ProxyGet => {
            let proxy = client.docker_proxy_get().await?;
            output::print_json(w, &proxy)?;
        }
        DockerAction::ProxySet { json } => {
            let proxy: serde_json::Value =
                serde_json::from_str(json).map_err(|e| anyhow::anyhow!("invalid JSON: {e}"))?;
            client.docker_proxy_set(&proxy).await?;
            output::print_success(w, "Updated HTTP proxy", fmt)?;
        }
    }
    Ok(())
}

async fn info(client: &UgosClient, fmt: OutputFormat, w: &mut impl Write) -> Result<()> {
    let host = client.host_info().await?;
    match fmt {
        OutputFormat::Table => {
            let rows = output::host_info_rows(&host);
            output::print_list(w, &rows, fmt)?;
        }
        OutputFormat::Json => {
            output::print_json(w, &host)?;
        }
    }
    Ok(())
}

// ── Builder helpers ─────────────────────────────────────────────────

fn parse_mem_limit(s: &str) -> i64 {
    let s = s.trim().to_lowercase();
    s.strip_suffix('g')
        .map(|n| n.parse::<i64>().unwrap_or(0) * 1024 * 1024 * 1024)
        .or_else(|| {
            s.strip_suffix('m')
                .map(|n| n.parse::<i64>().unwrap_or(0) * 1024 * 1024)
        })
        .unwrap_or_else(|| s.parse::<i64>().unwrap_or(0))
}

/// Live-captured default for `bridge` mode; UGOS sends this subnet
/// explicitly even though it's the engine default. Only "bridge" and "host"
/// are accepted by `build_container_spec`, and "host" needs no subnet entry.
fn default_subnet_settings(network: &str) -> Vec<ugos_client::types::docker::SubnetSetting> {
    if network == "bridge" {
        vec![ugos_client::types::docker::SubnetSetting {
            network_name: "bridge".to_owned(),
            subnet: "172.17.0.0/16".to_owned(),
        }]
    } else {
        vec![]
    }
}

#[allow(clippy::too_many_arguments, clippy::similar_names)]
fn build_container_spec(
    name: &str,
    image: &str,
    ports: &[String],
    envs: &[String],
    volumes: &[String],
    restart: &str,
    network: &str,
    privileged: bool,
    memory: Option<&String>,
    cpus: Option<&f64>,
) -> Result<ugos_client::types::docker::ContainerDetail> {
    // ── Validate ────────────────────────────────────────────────────
    anyhow::ensure!(!name.is_empty(), "container name cannot be empty");
    anyhow::ensure!(
        image
            .chars()
            .all(|c| c.is_alphanumeric() || "/:._-".contains(c)),
        "invalid image name: {image}"
    );
    for p in ports {
        let mapping = p.split('/').next().unwrap_or(p);
        let parts: Vec<&str> = mapping.split(':').collect();
        anyhow::ensure!(
            parts.len() == 2 && parts[0].parse::<u16>().is_ok() && parts[1].parse::<u16>().is_ok(),
            "invalid port mapping '{p}', expected host:container (e.g. 8080:80)"
        );
    }
    for e in envs {
        anyhow::ensure!(e.contains('='), "invalid env var '{e}', expected KEY=VALUE");
    }
    for v in volumes {
        anyhow::ensure!(
            v.contains(':'),
            "invalid volume '{v}', expected host_path:container_path"
        );
    }
    anyhow::ensure!(
        matches!(restart, "no" | "always" | "unless-stopped"),
        "invalid restart policy '{restart}', expected: no, always, unless-stopped"
    );
    anyhow::ensure!(
        matches!(network, "bridge" | "host"),
        "invalid network mode '{network}', expected: bridge, host"
    );
    if let Some(c) = cpus {
        anyhow::ensure!(*c >= 0.0, "CPU limit cannot be negative");
    }

    // ── Build ───────────────────────────────────────────────────────
    let img_ver = image.split_once(':').map_or("latest", |(_, t)| t);

    let port_mapping: Vec<ugos_client::types::docker::PortMapping> = ports
        .iter()
        .map(|p| {
            let (mapping, proto) = p
                .split_once('/')
                .map_or((p.as_str(), "tcp"), |(m, pr)| (m, pr));
            let (host, container) = mapping.split_once(':').unwrap_or(("0", mapping));
            ugos_client::types::docker::PortMapping {
                nas_port: host.parse::<i64>().unwrap_or(0),
                container_port: container.parse::<i64>().unwrap_or(0),
                port_type: proto.to_owned(),
            }
        })
        .collect();

    let env_vars: Vec<ugos_client::types::docker::EnvVar> = envs
        .iter()
        .filter_map(|e| {
            e.split_once('=')
                .map(|(k, v)| ugos_client::types::docker::EnvVar {
                    variable: k.to_owned(),
                    price: v.to_owned(),
                })
        })
        .collect();

    let vols: Vec<serde_json::Value> = volumes
        .iter()
        .filter_map(|v| {
            v.split_once(':')
                .map(|(host, ctr)| serde_json::json!({"hostPath": host, "containerPath": ctr}))
        })
        .collect();

    let mem_limit = memory.map_or(0, |s| parse_mem_limit(s));
    #[allow(clippy::cast_possible_truncation)]
    let cpu_limit = cpus.map_or(0, |c| (*c * 100.0) as i64);
    let no_restrictions = mem_limit == 0 && cpu_limit == 0;

    Ok(ugos_client::types::docker::ContainerDetail {
        image_name: image.to_owned(),
        image_version: img_ver.to_owned(),
        tag: image.to_owned(),
        container_name: name.to_owned(),
        cpu_limit: cpu_limit.into(),
        mem_limit,
        no_restrictions,
        network_mode: network.to_owned(),
        hardware_acceleration: false,
        gpu_ids: vec![],
        subnet_settings: default_subnet_settings(network),
        privileged_mode: privileged,
        abnormal_reset: restart != "no",
        run_container: true,
        port_mapping,
        volumes: if vols.is_empty() { None } else { Some(vols) },
        environment_variables: env_vars,
        container_run_command: vec![],
        perm_and_func: None,
        project_name: String::new(),
        image_id: String::new(),
    })
}

/// Derive an image display name from a path or URL: file name without its
/// extension.
fn default_iso_name(source: &str) -> String {
    let last = source.rsplit(['/', '\\']).next().unwrap_or(source);
    last.rsplit_once('.')
        .map_or(last, |(stem, _)| stem)
        .to_owned()
}

/// Build the registry login for `mirror-add`. The password arrives from the
/// environment or stdin; a trailing newline is dropped and an empty value is
/// refused rather than stored.
/// The registry login from `--registry-user` and the password source, if a
/// user was given.
fn registry_login(user: Option<&str>, from_stdin: bool) -> Result<Option<RegistryCredentials>> {
    let Some(user) = user else {
        return Ok(None);
    };
    let password = if from_stdin {
        let mut line = String::new();
        let _ = std::io::stdin()
            .read_line(&mut line)
            .context("reading the registry password from stdin")?;
        Some(line)
    } else {
        std::env::var("UGOS_REGISTRY_PASSWORD").ok()
    };
    Ok(Some(registry_credentials(user, password)?))
}

fn registry_credentials(user: &str, password: Option<String>) -> Result<RegistryCredentials> {
    let password = password
        .map(|value| value.trim_end_matches(['\r', '\n']).to_owned())
        .filter(|value| !value.is_empty());
    let Some(password) = password else {
        bail!(
            "--registry-user needs a password: set UGOS_REGISTRY_PASSWORD or pass \
             --registry-password-stdin"
        );
    };
    Ok(RegistryCredentials {
        user_name: user.to_owned(),
        password,
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    // ── registry_credentials ────────────────────────────────────────

    #[test]
    fn registry_credentials_trims_the_line_ending() {
        let found = registry_credentials("me", Some("token\r\n".into())).unwrap();
        assert_eq!(found.user_name, "me");
        assert_eq!(found.password, "token");
    }

    #[test]
    fn registry_credentials_refuse_a_missing_or_empty_password() {
        assert!(registry_credentials("me", None).is_err());
        assert!(registry_credentials("me", Some("\n".into())).is_err());
    }

    // ── parse_mem_limit ─────────────────────────────────────────────

    #[test]
    fn parse_mem_limit_megabytes() {
        assert_eq!(parse_mem_limit("512m"), 512 * 1024 * 1024);
    }

    #[test]
    fn parse_mem_limit_gigabytes() {
        assert_eq!(parse_mem_limit("2g"), 2 * 1024 * 1024 * 1024);
    }

    #[test]
    fn parse_mem_limit_raw_bytes() {
        assert_eq!(parse_mem_limit("1048576"), 1_048_576);
    }

    #[test]
    fn parse_mem_limit_garbage() {
        assert_eq!(parse_mem_limit("abc"), 0);
    }

    #[test]
    fn parse_mem_limit_case_insensitive() {
        assert_eq!(parse_mem_limit("1G"), 1024 * 1024 * 1024);
        assert_eq!(parse_mem_limit("256M"), 256 * 1024 * 1024);
    }

    // ── build_container_spec validation ─────────────────────────────

    #[test]
    fn container_spec_valid() {
        let spec = build_container_spec(
            "test",
            "nginx:latest",
            &["8080:80".into()],
            &["FOO=bar".into()],
            &["/data:/data".into()],
            "no",
            "bridge",
            false,
            None,
            None,
        );
        assert!(spec.is_ok());
        let s = spec.unwrap();
        assert_eq!(s.container_name, "test");
        assert_eq!(s.image_name, "nginx:latest");
        assert_eq!(s.image_version, "latest");
        assert_eq!(s.tag, "nginx:latest");
        assert!(s.no_restrictions);
        assert!(!s.abnormal_reset);
    }

    #[test]
    fn container_spec_image_no_tag() {
        let spec = build_container_spec(
            "test",
            "nginx",
            &[],
            &[],
            &[],
            "no",
            "bridge",
            false,
            None,
            None,
        )
        .unwrap();
        assert_eq!(spec.image_name, "nginx");
        assert_eq!(spec.image_version, "latest");
    }

    #[test]
    fn container_spec_bad_port() {
        let err = build_container_spec(
            "test",
            "nginx",
            &["abc:def".into()],
            &[],
            &[],
            "no",
            "bridge",
            false,
            None,
            None,
        );
        assert!(err.is_err());
        assert!(
            err.unwrap_err()
                .to_string()
                .contains("invalid port mapping")
        );
    }

    #[test]
    fn container_spec_bad_env() {
        let err = build_container_spec(
            "test",
            "nginx",
            &[],
            &["NOEQUALS".into()],
            &[],
            "no",
            "bridge",
            false,
            None,
            None,
        );
        assert!(err.is_err());
        assert!(err.unwrap_err().to_string().contains("invalid env var"));
    }

    #[test]
    fn container_spec_bad_volume() {
        let err = build_container_spec(
            "test",
            "nginx",
            &[],
            &[],
            &["nocolon".into()],
            "no",
            "bridge",
            false,
            None,
            None,
        );
        assert!(err.is_err());
        assert!(err.unwrap_err().to_string().contains("invalid volume"));
    }

    #[test]
    fn container_spec_bad_restart() {
        let err = build_container_spec(
            "test",
            "nginx",
            &[],
            &[],
            &[],
            "bogus",
            "bridge",
            false,
            None,
            None,
        );
        assert!(err.is_err());
        assert!(
            err.unwrap_err()
                .to_string()
                .contains("invalid restart policy")
        );
    }

    #[test]
    fn container_spec_bad_network() {
        let err = build_container_spec(
            "test",
            "nginx",
            &[],
            &[],
            &[],
            "no",
            "overlay",
            false,
            None,
            None,
        );
        assert!(err.is_err());
        assert!(
            err.unwrap_err()
                .to_string()
                .contains("invalid network mode")
        );
    }

    #[test]
    fn container_spec_memory_limit() {
        let mem = "512m".to_string();
        let spec = build_container_spec(
            "test",
            "nginx",
            &[],
            &[],
            &[],
            "no",
            "bridge",
            false,
            Some(&mem),
            None,
        )
        .unwrap();
        assert_eq!(spec.mem_limit, 512 * 1024 * 1024);
        assert!(!spec.no_restrictions);
    }

    #[test]
    fn container_spec_restart_unless_stopped() {
        let spec = build_container_spec(
            "test",
            "nginx",
            &[],
            &[],
            &[],
            "unless-stopped",
            "bridge",
            false,
            None,
            None,
        )
        .unwrap();
        assert!(spec.abnormal_reset);
    }
}
