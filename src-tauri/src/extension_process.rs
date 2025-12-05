use crate::extension_models::{ExtensionInput, ExtensionOutput};
use crate::extension_protocol::JsonRpcProtocol;
use std::io::{BufRead, BufReader};
use std::process::{Child, Command, Stdio};
use std::path::Path;

/// Manages an extension process
pub struct ExtensionProcess {
    process: Child,
    request_id: u64,
}

impl ExtensionProcess {
    /// Starts a new extension process
    pub fn start(executable_path: &Path) -> Result<Self, String> {
        let process = Command::new(executable_path)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| format!("Failed to start extension process: {}", e))?;
        
        Ok(ExtensionProcess {
            process,
            request_id: 0,
        })
    }
    
    /// Executes the extension with the given input
    pub fn execute(&mut self, input: ExtensionInput) -> Result<ExtensionOutput, String> {
        self.request_id += 1;
        let params = serde_json::to_value(&input)
            .map_err(|e| format!("Failed to serialize input: {}", e))?;
        
        // Send request
        let stdin = self.process.stdin.as_mut()
            .ok_or("Failed to get stdin")?;
        
        JsonRpcProtocol::send_request(stdin, "execute", params, self.request_id)?;
        
        // Read response
        let stdout = self.process.stdout.as_mut()
            .ok_or("Failed to get stdout")?;
        
        let mut response_str = String::new();
        let mut reader = BufReader::new(stdout);
        reader
            .read_line(&mut response_str)
            .map_err(|e| format!("Failed to read response: {}", e))?;
        
        if response_str.is_empty() {
            return Err("Extension process closed unexpectedly".to_string());
        }
        
        let response = JsonRpcProtocol::deserialize_response(&response_str)?;
        
        if let Some(error) = response.error {
            return Err(format!("Extension error: {}", error.message));
        }
        
        let result = response.result
            .ok_or("No result in response")?;
        
        serde_json::from_value(result)
            .map_err(|e| format!("Failed to deserialize output: {}", e))
    }
    
    /// Terminates the extension process
    pub fn terminate(&mut self) -> Result<(), String> {
        self.process.kill()
            .map_err(|e| format!("Failed to terminate process: {}", e))
    }
    
    /// Checks if the process is still running
    pub fn is_running(&mut self) -> bool {
        match self.process.try_wait() {
            Ok(Some(_)) => false,
            Ok(None) => true,
            Err(_) => false,
        }
    }
}

impl Drop for ExtensionProcess {
    fn drop(&mut self) {
        let _ = self.terminate();
    }
}
