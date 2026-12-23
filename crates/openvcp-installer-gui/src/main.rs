slint::include_modules!();

use std::process::Command;
use std::rc::Rc;

#[derive(Clone, Debug)]
struct WizardState {
    step: i32,
    selected_boot: i32,
    safe_mode: bool,
    boot_info: String,
    error: String,
    progress: i32,
    show_logs: bool,
    accept_terms: String,
    target_disk: String,
    filesystem: String,
    country: String,
    timezone: String,
    keyboard: String,
    admin_user: String,
    admin_pass: String,
    admin_pass_confirm: String,
    nic: String,
    hostname: String,
    address_mode: String,
    ip_cidr: String,
    gateway: String,
    dns: String,
    role: String,
    cluster_name: String,
    join_endpoint: String,
    join_token: String,
    confirm_install: String,
}

impl Default for WizardState {
    fn default() -> Self {
        Self {
            step: -1,
            selected_boot: 0,
            safe_mode: false,
            boot_info: String::new(),
            error: String::new(),
            progress: 0,
            show_logs: false,
            accept_terms: "No".into(),
            target_disk: String::new(),
            filesystem: "ext4".into(),
            country: "Brazil".into(),
            timezone: "America/Sao_Paulo".into(),
            keyboard: "Portuguese (ABNT2)".into(),
            admin_user: "admin".into(),
            admin_pass: String::new(),
            admin_pass_confirm: String::new(),
            nic: "eth0".into(),
            hostname: "openvcp-01".into(),
            address_mode: "Static".into(),
            ip_cidr: String::new(),
            gateway: String::new(),
            dns: String::new(),
            role: "Standalone".into(),
            cluster_name: "openvcp-cluster".into(),
            join_endpoint: String::new(),
            join_token: String::new(),
            confirm_install: "No".into(),
        }
    }
}

impl WizardState {
    fn sync_to_ui(&self, ui: &AppWindow) {
        ui.set_step(self.step);
        ui.set_selected_boot(self.selected_boot);
        ui.set_safe_mode(self.safe_mode);
        ui.set_boot_info(self.boot_info.clone().into());
        ui.set_error_message(self.error.clone().into());
        ui.set_progress(self.progress);
        ui.set_show_logs(self.show_logs);
        ui.set_accept_terms(self.accept_terms.clone().into());
        ui.set_target_disk(self.target_disk.clone().into());
        ui.set_filesystem(self.filesystem.clone().into());
        ui.set_country(self.country.clone().into());
        ui.set_timezone(self.timezone.clone().into());
        ui.set_keyboard(self.keyboard.clone().into());
        ui.set_admin_user(self.admin_user.clone().into());
        ui.set_admin_pass(self.admin_pass.clone().into());
        ui.set_admin_pass_confirm(self.admin_pass_confirm.clone().into());
        ui.set_nic(self.nic.clone().into());
        ui.set_hostname(self.hostname.clone().into());
        ui.set_address_mode(self.address_mode.clone().into());
        ui.set_ip_cidr(self.ip_cidr.clone().into());
        ui.set_gateway(self.gateway.clone().into());
        ui.set_dns(self.dns.clone().into());
        ui.set_role(self.role.clone().into());
        ui.set_cluster_name(self.cluster_name.clone().into());
        ui.set_join_endpoint(self.join_endpoint.clone().into());
        ui.set_join_token(self.join_token.clone().into());
        ui.set_confirm_install(self.confirm_install.clone().into());
    }

    fn pull_from_ui(&mut self, ui: &AppWindow) {
        self.accept_terms = ui.get_accept_terms().to_string();
        self.target_disk = ui.get_target_disk().to_string();
        self.filesystem = ui.get_filesystem().to_string();
        self.country = ui.get_country().to_string();
        self.timezone = ui.get_timezone().to_string();
        self.keyboard = ui.get_keyboard().to_string();
        self.admin_user = ui.get_admin_user().to_string();
        self.admin_pass = ui.get_admin_pass().to_string();
        self.admin_pass_confirm = ui.get_admin_pass_confirm().to_string();
        self.nic = ui.get_nic().to_string();
        self.hostname = ui.get_hostname().to_string();
        self.address_mode = ui.get_address_mode().to_string();
        self.ip_cidr = ui.get_ip_cidr().to_string();
        self.gateway = ui.get_gateway().to_string();
        self.dns = ui.get_dns().to_string();
        self.role = ui.get_role().to_string();
        self.cluster_name = ui.get_cluster_name().to_string();
        self.join_endpoint = ui.get_join_endpoint().to_string();
        self.join_token = ui.get_join_token().to_string();
        self.confirm_install = ui.get_confirm_install().to_string();
    }
}

fn valid_cidr(s: &str) -> bool {
    let parts: Vec<&str> = s.split('/').collect();
    if parts.len() != 2 {
        return false;
    }
    let mask_ok = parts[1].parse::<u8>().map(|m| m <= 32).unwrap_or(false);
    let octets: Vec<&str> = parts[0].split('.').collect();
    mask_ok && octets.len() == 4 && octets.iter().all(|o| o.parse::<u8>().is_ok())
}

fn detected_disks() -> Vec<slint::SharedString> {
    let output = match Command::new("lsblk")
        .args(["--nodeps", "--noheadings", "--output", "PATH,SIZE,TYPE"])
        .output()
    {
        Ok(output) if output.status.success() => output,
        _ => return vec!["No detected disk available".into()],
    };
    let mut disks = Vec::new();
    for line in String::from_utf8_lossy(&output.stdout).lines() {
        let columns: Vec<_> = line.split_whitespace().collect();
        if columns.len() >= 3 && columns[2] == "disk" && columns[0].starts_with("/dev/") {
            disks.push(format!("{}  |  {}", columns[0], columns[1]).into());
        }
    }
    if disks.is_empty() {
        disks.push("No detected disk available".into());
    }
    disks
}

fn validate(state: &WizardState) -> Result<(), String> {
    match state.step {
        1 if state.accept_terms != "Yes" => {
            Err("Accept the OpenVCP OS license to continue.".into())
        }
        5 if state.admin_user.trim().is_empty()
            || state.admin_pass.len() < 8
            || state.admin_pass != state.admin_pass_confirm =>
        {
            Err("Enter a password of at least 8 characters and matching confirmation.".into())
        }
        6 if state.hostname.trim().is_empty()
            || (state.address_mode == "Static" && !valid_cidr(&state.ip_cidr)) =>
        {
            Err("Enter a hostname and a valid IPv4/CIDR.".into())
        }
        8 if (state.role == "Create cluster" && state.cluster_name.trim().is_empty())
            || (state.role == "Join cluster"
                && (state.join_endpoint.trim().is_empty() || state.join_token.is_empty())) =>
        {
            Err("Complete the cluster fields.".into())
        }
        9 if state.confirm_install != "Yes" => Err("Confirm the selected target disk.".into()),
        9 => {
            Err("The persistent installation backend is not connected. No disk was changed.".into())
        }
        _ => Ok(()),
    }
}

fn main() -> Result<(), slint::PlatformError> {
    let ui = AppWindow::new()?;
    let disks = detected_disks();
    ui.set_disk_options(slint::ModelRc::new(slint::VecModel::from(disks.clone())));
    let state = Rc::new(std::cell::RefCell::new(WizardState::default()));
    if let Some(first_disk) = disks.first() {
        state.borrow_mut().target_disk = first_disk.to_string();
    }
    if let Ok(v) = std::env::var("OPENVCP_INSTALLER_START_STEP") {
        if let Ok(step) = v.parse::<i32>() {
            let mut s = state.borrow_mut();
            s.step = step.clamp(-1, 9);
            if s.step >= 0 {
                s.boot_info.clear();
            }
            if s.step == 9 {
                s.progress = 0;
            }
        }
    }
    state.borrow().sync_to_ui(&ui);

    // boot selection
    {
        let ui_weak = ui.as_weak();
        let state = state.clone();
        ui.on_request_boot(move |idx| {
            let Some(ui) = ui_weak.upgrade() else {
                return;
            };
            let mut s = state.borrow_mut();
            s.selected_boot = idx;
            if idx < 2 {
                s.safe_mode = idx == 1;
                s.step = 0;
                s.boot_info.clear();
            } else {
                s.boot_info = match idx {
                    2 => "Hardware diagnostics are not available from this installer build.",
                    3 => "Recovery tools are not available from this installer build.",
                    4 => "Local disk boot is handled by the firmware menu.",
                    _ => "",
                }
                .to_string();
            }
            s.error.clear();
            s.sync_to_ui(&ui);
        });
    }

    // next
    {
        let ui_weak = ui.as_weak();
        let state = state.clone();
        ui.on_request_next(move || {
            let Some(ui) = ui_weak.upgrade() else {
                return;
            };
            let mut s = state.borrow_mut();
            s.pull_from_ui(&ui);
            match validate(&s) {
                Err(msg) => {
                    s.error = msg;
                    s.sync_to_ui(&ui);
                }
                Ok(()) => {
                    s.error.clear();
                    if s.step < 9 {
                        s.step += 1;
                    }
                    s.sync_to_ui(&ui);
                }
            }
        });
    }

    // back
    {
        let ui_weak = ui.as_weak();
        let state = state.clone();
        ui.on_request_back(move || {
            let Some(ui) = ui_weak.upgrade() else {
                return;
            };
            let mut s = state.borrow_mut();
            s.pull_from_ui(&ui);
            if s.step >= 0 && s.step < 9 {
                s.step -= 1;
                s.error.clear();
            }
            s.sync_to_ui(&ui);
        });
    }

    // toggle logs
    {
        let ui_weak = ui.as_weak();
        let state = state.clone();
        ui.on_request_toggle_logs(move || {
            let Some(ui) = ui_weak.upgrade() else {
                return;
            };
            let mut s = state.borrow_mut();
            s.show_logs = !s.show_logs;
            s.sync_to_ui(&ui);
        });
    }

    // cancel
    {
        let ui_weak = ui.as_weak();
        let state = state.clone();
        ui.on_request_cancel(move || {
            let Some(ui) = ui_weak.upgrade() else {
                return;
            };
            let mut s = state.borrow_mut();
            s.step = -1;
            s.error.clear();
            s.boot_info = "Installer cancelled.".into();
            s.sync_to_ui(&ui);
        });
    }

    // finish
    {
        let ui_weak = ui.as_weak();
        let state = state.clone();
        ui.on_request_finish(move || {
            let Some(ui) = ui_weak.upgrade() else {
                return;
            };
            let mut s = state.borrow_mut();
            s.admin_pass.clear();
            s.admin_pass_confirm.clear();
            s.join_token.clear();
            s.confirm_install = "No".into();
            s.progress = 0;
            s.step = -1;
            s.selected_boot = 0;
            s.boot_info = "Installer closed. No disk changes were made.".into();
            s.error.clear();
            s.show_logs = false;
            s.sync_to_ui(&ui);
        });
    }

    ui.run()
}

#[cfg(test)]
mod tests {
    use super::{valid_cidr, validate, WizardState};

    #[test]
    fn cidr_validation_rejects_invalid_addresses_and_prefixes() {
        assert!(valid_cidr("192.0.2.10/24"));
        assert!(!valid_cidr("192.0.2.300/24"));
        assert!(!valid_cidr("192.0.2.10/33"));
        assert!(!valid_cidr("192.0.2.10"));
    }

    #[test]
    fn installer_does_not_advance_without_a_persistent_backend() {
        let mut state = WizardState::default();
        state.step = 9;
        state.confirm_install = "Yes".into();
        let error = validate(&state).expect_err("installation must fail closed");
        assert!(error.contains("backend is not connected"));
        assert!(error.contains("No disk was changed"));
    }
}
