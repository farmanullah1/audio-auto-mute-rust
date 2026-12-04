use std::time::Instant;

#[derive(Debug, Clone, Default)]
pub struct EarphoneBatteryInfo {
    pub overall: Option<u32>,
    pub left: Option<u32>,
    pub right: Option<u32>,
    pub case: Option<u32>,
    pub charging_overall: Option<bool>,
    pub charging_left: Option<bool>,
    pub charging_right: Option<bool>,
    pub charging_case: Option<bool>,
    pub is_live: bool,
    pub last_updated: Option<Instant>,
    pub device_name: String,
}

impl EarphoneBatteryInfo {
    pub fn format_percentage(&self, val: Option<u32>) -> String {
        match val {
            Some(v) => {
                if !self.is_live {
                    format!("Last known: {}%", v)
                } else {
                    format!("{}%", v)
                }
            }
            None => "Not available".to_string(),
        }
    }

    pub fn format_charging(&self, val: Option<bool>) -> String {
        match val {
            Some(true) => "Yes".to_string(),
            Some(false) => "No".to_string(),
            None => "N/A".to_string(),
        }
    }

    pub fn summary_str(&self) -> String {
        let mut parts: Vec<String> = Vec::new();
        if let Some(v) = self.left {
            parts.push(format!("Left={}", self.format_percentage(Some(v))));
        }
        if let Some(v) = self.right {
            parts.push(format!("Right={}", self.format_percentage(Some(v))));
        }
        if let Some(v) = self.case {
            parts.push(format!("Case={}", self.format_percentage(Some(v))));
        }
        if let Some(v) = self.overall {
            parts.push(format!("Overall={}", self.format_percentage(Some(v))));
        }
        if parts.is_empty() {
            return "Not available".to_string();
        }
        let status_tag = if self.is_live { "" } else { " (Disconnected)" };
        format!("{}{}", parts.join(", "), status_tag)
    }
}

pub fn print_battery_summary(info: &EarphoneBatteryInfo, target_name: Option<&str>) {
    println!("\n{}", "=".repeat(50));
    println!(" Wireless Earphone Status");
    println!("{}", "=".repeat(50));
    if let Some(name) = target_name {
        println!("Target:          {}", name);
    }
    println!("Device:          {}", info.device_name);
    let conn_str = if info.is_live && (info.overall.is_some() || info.left.is_some()) {
        "Connected"
    } else {
        "Disconnected / Standby"
    };
    println!("Connection:      {}\n", conn_str);
    println!("Left Earbud:     {}", info.format_percentage(info.left));
    println!("Right Earbud:    {}", info.format_percentage(info.right));
    println!("Charging Case:   {}", info.format_percentage(info.case));
    if info.overall.is_some()
        || (info.left.is_none() && info.right.is_none() && info.case.is_none())
    {
        println!("Overall Battery: {}", info.format_percentage(info.overall));
    }
    println!("\nCharging:");
    println!(
        "Left:            {}",
        info.format_charging(info.charging_left)
    );
    println!(
        "Right:           {}",
        info.format_charging(info.charging_right)
    );
    println!(
        "Case:            {}",
        info.format_charging(info.charging_case)
    );
    if info.overall.is_some()
        || (info.charging_left.is_none()
            && info.charging_right.is_none()
            && info.charging_case.is_none())
    {
        println!(
            "Overall:         {}",
            info.format_charging(info.charging_overall)
        );
    }
    println!("{}", "=".repeat(50));
    println!();
}
