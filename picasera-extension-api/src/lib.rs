use serde::{Deserialize, Serialize};
use std::io::{self, BufRead, Write};

/// Photo information passed to extensions
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PhotoInfo {
    pub path: String,
    pub metadata: PhotoMetadata,
}

/// Photo metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PhotoMetadata {
    pub width: u32,
    pub height: u32,
    pub date_created: i64,
    pub exif: Option<serde_json::Value>,
}

/// Input data for extension execution
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtensionInput {
    pub photos: Vec<PhotoInfo>,
    pub settings: serde_json::Value,
    pub output_dir: Option<String>,
}

/// Output data from extension execution
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtensionOutput {
    pub success: bool,
    pub message: Option<String>,
    pub created_files: Vec<String>,
    pub modified_files: Vec<String>,
    pub data: Option<serde_json::Value>,
}

/// JSON-RPC request structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JsonRpcRequest {
    pub jsonrpc: String,
    pub method: String,
    pub params: serde_json::Value,
    pub id: u64,
}

/// JSON-RPC response structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JsonRpcResponse {
    pub jsonrpc: String,
    pub result: Option<serde_json::Value>,
    pub error: Option<JsonRpcError>,
    pub id: u64,
}

/// JSON-RPC error structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JsonRpcError {
    pub code: i32,
    pub message: String,
    pub data: Option<serde_json::Value>,
}

/// Extension context for handling I/O
pub struct ExtensionContext {
    stdin: io::Stdin,
    stdout: io::Stdout,
}

impl ExtensionContext {
    /// Creates a new extension context
    pub fn new() -> Self {
        Self {
            stdin: io::stdin(),
            stdout: io::stdout(),
        }
    }
    
    /// Reads a JSON-RPC request from stdin
    pub fn read_request(&self) -> Result<JsonRpcRequest, String> {
        let mut line = String::new();
        let stdin = self.stdin.lock();
        let mut reader = io::BufReader::new(stdin);
        
        reader
            .read_line(&mut line)
            .map_err(|e| format!("Failed to read request: {}", e))?;
        
        serde_json::from_str(&line)
            .map_err(|e| format!("Failed to parse request: {}", e))
    }
    
    /// Sends a JSON-RPC response to stdout
    pub fn send_response(&mut self, response: JsonRpcResponse) -> Result<(), String> {
        let json = serde_json::to_string(&response)
            .map_err(|e| format!("Failed to serialize response: {}", e))?;
        
        writeln!(self.stdout, "{}", json)
            .map_err(|e| format!("Failed to write response: {}", e))?;
        
        self.stdout
            .flush()
            .map_err(|e| format!("Failed to flush stdout: {}", e))?;
        
        Ok(())
    }
    
    /// Creates a success response
    pub fn success_response(id: u64, result: serde_json::Value) -> JsonRpcResponse {
        JsonRpcResponse {
            jsonrpc: "2.0".to_string(),
            result: Some(result),
            error: None,
            id,
        }
    }
    
    /// Creates an error response
    pub fn error_response(id: u64, code: i32, message: String) -> JsonRpcResponse {
        JsonRpcResponse {
            jsonrpc: "2.0".to_string(),
            result: None,
            error: Some(JsonRpcError {
                code,
                message,
                data: None,
            }),
            id,
        }
    }
}

impl Default for ExtensionContext {
    fn default() -> Self {
        Self::new()
    }
}

/// Main entry point for extensions
/// 
/// This function handles the JSON-RPC protocol and calls the provided handler
/// for the "execute" method.
/// 
/// # Example
/// 
/// ```no_run
/// use picasera_extension_api::{run_extension, ExtensionInput, ExtensionOutput};
/// 
/// fn main() {
///     run_extension(|input| {
///         // Process photos
///         Ok(ExtensionOutput {
///             success: true,
///             message: Some("Processing complete".to_string()),
///             created_files: vec![],
///             modified_files: vec![],
///             data: None,
///         })
///     });
/// }
/// ```
pub fn run_extension<F>(handler: F)
where
    F: Fn(ExtensionInput) -> Result<ExtensionOutput, String>,
{
    let mut ctx = ExtensionContext::new();
    
    loop {
        // Read request
        let request = match ctx.read_request() {
            Ok(req) => req,
            Err(e) => {
                eprintln!("Failed to read request: {}", e);
                break;
            }
        };
        
        // Handle request
        let response = match request.method.as_str() {
            "execute" => {
                // Parse input
                let input: ExtensionInput = match serde_json::from_value(request.params) {
                    Ok(input) => input,
                    Err(e) => {
                        let error_response = ExtensionContext::error_response(
                            request.id,
                            -32602,
                            format!("Invalid params: {}", e),
                        );
                        if let Err(e) = ctx.send_response(error_response) {
                            eprintln!("Failed to send error response: {}", e);
                        }
                        continue;
                    }
                };
                
                // Execute handler
                match handler(input) {
                    Ok(output) => {
                        let result = serde_json::to_value(output).unwrap();
                        ExtensionContext::success_response(request.id, result)
                    }
                    Err(e) => {
                        ExtensionContext::error_response(request.id, -32000, e)
                    }
                }
            }
            _ => {
                ExtensionContext::error_response(
                    request.id,
                    -32601,
                    format!("Method not found: {}", request.method),
                )
            }
        };
        
        // Send response
        if let Err(e) = ctx.send_response(response) {
            eprintln!("Failed to send response: {}", e);
            break;
        }
    }
}

/// Helper function to create a success output
pub fn success(message: impl Into<String>) -> ExtensionOutput {
    ExtensionOutput {
        success: true,
        message: Some(message.into()),
        created_files: vec![],
        modified_files: vec![],
        data: None,
    }
}

/// Helper function to create an error output
pub fn error(message: impl Into<String>) -> Result<ExtensionOutput, String> {
    Err(message.into())
}

/// Helper function to create an output with created files
pub fn with_created_files(message: impl Into<String>, files: Vec<String>) -> ExtensionOutput {
    ExtensionOutput {
        success: true,
        message: Some(message.into()),
        created_files: files,
        modified_files: vec![],
        data: None,
    }
}

/// Helper function to create an output with modified files
pub fn with_modified_files(message: impl Into<String>, files: Vec<String>) -> ExtensionOutput {
    ExtensionOutput {
        success: true,
        message: Some(message.into()),
        created_files: vec![],
        modified_files: files,
        data: None,
    }
}
