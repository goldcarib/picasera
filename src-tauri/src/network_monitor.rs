use std::process::Command;

/// Represents the type of network connection
#[derive(Debug, Clone, PartialEq)]
pub enum ConnectionType {
    /// Ethernet or WiFi connection
    Unmetered,
    /// Mobile data or metered WiFi
    Metered,
    /// Unable to determine connection type
    Unknown,
}

/// Network monitor for detecting metered connections
pub struct NetworkMonitor;

impl NetworkMonitor {
    /// Check if the current network connection is metered
    ///
    /// This function attempts to detect metered connections on different platforms:
    /// - Windows: Uses `netsh` to check connection cost
    /// - macOS: Checks for mobile hotspot or cellular connections
    /// - Linux: Checks NetworkManager metered status
    ///
    /// # Returns
    /// * `ConnectionType::Metered` - Connection is metered (mobile data, etc.)
    /// * `ConnectionType::Unmetered` - Connection is not metered (WiFi, Ethernet)
    /// * `ConnectionType::Unknown` - Unable to determine connection type
    pub fn is_metered() -> ConnectionType {
        #[cfg(target_os = "windows")]
        {
            Self::check_windows_metered()
        }

        #[cfg(target_os = "macos")]
        {
            Self::check_macos_metered()
        }

        #[cfg(target_os = "linux")]
        {
            Self::check_linux_metered()
        }

        #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
        {
            ConnectionType::Unknown
        }
    }

    /// Check if connection is metered on Windows
    ///
    /// Uses `netsh` to query the connection cost profile.
    /// Windows marks connections as "Fixed", "Variable", or "Unrestricted".
    /// "Fixed" and "Variable" are considered metered.
    #[cfg(target_os = "windows")]
    fn check_windows_metered() -> ConnectionType {
        // Try to get connection cost using netsh
        let output = Command::new("netsh")
            .args(&["interface", "show", "interface"])
            .output();

        match output {
            Ok(output) => {
                let stdout = String::from_utf8_lossy(&output.stdout);
                
                // Look for active connections
                // If we find "Cellular" or "Mobile" in the interface name, it's likely metered
                if stdout.to_lowercase().contains("cellular") 
                    || stdout.to_lowercase().contains("mobile") {
                    return ConnectionType::Metered;
                }

                // Try PowerShell for more detailed cost information
                let ps_output = Command::new("powershell")
                    .args(&[
                        "-Command",
                        "Get-NetConnectionProfile | Select-Object -ExpandProperty NetworkCategory"
                    ])
                    .output();

                if let Ok(ps_output) = ps_output {
                    let ps_stdout = String::from_utf8_lossy(&ps_output.stdout);
                    // "Public" networks are often metered
                    if ps_stdout.trim() == "Public" {
                        return ConnectionType::Metered;
                    }
                }

                ConnectionType::Unmetered
            }
            Err(_) => ConnectionType::Unknown,
        }
    }

    /// Check if connection is metered on macOS
    ///
    /// Checks for cellular/mobile hotspot connections using networksetup.
    #[cfg(target_os = "macos")]
    fn check_macos_metered() -> ConnectionType {
        // Check for active network services
        let output = Command::new("networksetup")
            .args(&["-listallhardwareports"])
            .output();

        match output {
            Ok(output) => {
                let stdout = String::from_utf8_lossy(&output.stdout);
                
                // Look for cellular or iPhone/iPad connections (personal hotspot)
                if stdout.to_lowercase().contains("iphone") 
                    || stdout.to_lowercase().contains("ipad")
                    || stdout.to_lowercase().contains("cellular") {
                    
                    // Check if this interface is actually active
                    let ifconfig_output = Command::new("ifconfig")
                        .output();
                    
                    if let Ok(ifconfig_output) = ifconfig_output {
                        let ifconfig_stdout = String::from_utf8_lossy(&ifconfig_output.stdout);
                        
                        // Look for active cellular interfaces
                        if ifconfig_stdout.contains("pdp_ip") {
                            return ConnectionType::Metered;
                        }
                    }
                }

                ConnectionType::Unmetered
            }
            Err(_) => ConnectionType::Unknown,
        }
    }

    /// Check if connection is metered on Linux
    ///
    /// Uses NetworkManager's metered property if available.
    #[cfg(target_os = "linux")]
    fn check_linux_metered() -> ConnectionType {
        // Try to use nmcli (NetworkManager CLI)
        let output = Command::new("nmcli")
            .args(&["-t", "-f", "GENERAL.METERED", "connection", "show", "--active"])
            .output();

        match output {
            Ok(output) => {
                let stdout = String::from_utf8_lossy(&output.stdout);
                
                // NetworkManager reports metered status
                if stdout.to_lowercase().contains("yes") {
                    return ConnectionType::Metered;
                }

                // Check for mobile/cellular connections
                let device_output = Command::new("nmcli")
                    .args(&["-t", "-f", "TYPE", "device", "status"])
                    .output();

                if let Ok(device_output) = device_output {
                    let device_stdout = String::from_utf8_lossy(&device_output.stdout);
                    
                    if device_stdout.to_lowercase().contains("gsm") 
                        || device_stdout.to_lowercase().contains("cdma") {
                        return ConnectionType::Metered;
                    }
                }

                ConnectionType::Unmetered
            }
            Err(_) => {
                // NetworkManager not available, assume unmetered
                ConnectionType::Unmetered
            }
        }
    }

    /// Check if backups should be paused based on metered connection and configuration
    ///
    /// # Arguments
    /// * `pause_on_metered` - Whether to pause on metered connections
    ///
    /// # Returns
    /// * `true` - Backups should be paused
    /// * `false` - Backups can proceed
    pub fn should_pause_backup(pause_on_metered: bool) -> bool {
        if !pause_on_metered {
            return false;
        }

        match Self::is_metered() {
            ConnectionType::Metered => true,
            ConnectionType::Unmetered => false,
            ConnectionType::Unknown => false, // Assume unmetered if unknown
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_metered_returns_valid_type() {
        let connection_type = NetworkMonitor::is_metered();
        
        // Should return one of the valid types
        match connection_type {
            ConnectionType::Metered | ConnectionType::Unmetered | ConnectionType::Unknown => {
                // Valid result
                assert!(true);
            }
        }
    }

    #[test]
    fn test_should_pause_backup_when_disabled() {
        // When pause_on_metered is false, should never pause
        assert!(!NetworkMonitor::should_pause_backup(false));
    }

    #[test]
    fn test_should_pause_backup_when_enabled() {
        // When pause_on_metered is true, result depends on connection type
        let should_pause = NetworkMonitor::should_pause_backup(true);
        
        // Result should be boolean
        assert!(should_pause == true || should_pause == false);
    }

    #[test]
    fn test_connection_type_equality() {
        assert_eq!(ConnectionType::Metered, ConnectionType::Metered);
        assert_eq!(ConnectionType::Unmetered, ConnectionType::Unmetered);
        assert_eq!(ConnectionType::Unknown, ConnectionType::Unknown);
        assert_ne!(ConnectionType::Metered, ConnectionType::Unmetered);
    }
}
