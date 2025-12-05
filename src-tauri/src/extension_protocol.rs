use crate::extension_models::{JsonRpcRequest, JsonRpcResponse, JsonRpcError};
use serde_json;
use std::io::{BufRead, BufReader, Write};
use std::process::{ChildStdin, ChildStdout};

/// JSON-RPC protocol handler for extension communication
pub struct JsonRpcProtocol;

impl JsonRpcProtocol {
    /// Serializes a JSON-RPC request
    pub fn serialize_request(method: &str, params: serde_json::Value, id: u64) -> Result<String, String> {
        let request = JsonRpcRequest {
            jsonrpc: "2.0".to_string(),
            method: method.to_string(),
            params,
            id,
        };
        
        serde_json::to_string(&request)
            .map_err(|e| format!("Failed to serialize JSON-RPC request: {}", e))
    }
    
    /// Deserializes a JSON-RPC response
    pub fn deserialize_response(response_str: &str) -> Result<JsonRpcResponse, String> {
        serde_json::from_str(response_str)
            .map_err(|e| format!("Failed to deserialize JSON-RPC response: {}", e))
    }
    
    /// Creates a success response
    pub fn create_success_response(result: serde_json::Value, id: u64) -> JsonRpcResponse {
        JsonRpcResponse {
            jsonrpc: "2.0".to_string(),
            result: Some(result),
            error: None,
            id,
        }
    }
    
    /// Creates an error response
    pub fn create_error_response(code: i32, message: &str, id: u64) -> JsonRpcResponse {
        JsonRpcResponse {
            jsonrpc: "2.0".to_string(),
            result: None,
            error: Some(JsonRpcError {
                code,
                message: message.to_string(),
                data: None,
            }),
            id,
        }
    }
    
    /// Validates a JSON-RPC request
    pub fn validate_request(request: &JsonRpcRequest) -> Result<(), String> {
        if request.jsonrpc != "2.0" {
            return Err(format!("Invalid JSON-RPC version: {}", request.jsonrpc));
        }
        
        if request.method.is_empty() {
            return Err("Method cannot be empty".to_string());
        }
        
        Ok(())
    }
    
    /// Validates a JSON-RPC response
    pub fn validate_response(response: &JsonRpcResponse) -> Result<(), String> {
        if response.jsonrpc != "2.0" {
            return Err(format!("Invalid JSON-RPC version: {}", response.jsonrpc));
        }
        
        // Response must have either result or error, but not both
        match (&response.result, &response.error) {
            (Some(_), Some(_)) => Err("Response cannot have both result and error".to_string()),
            (None, None) => Err("Response must have either result or error".to_string()),
            _ => Ok(()),
        }
    }
    
    /// Sends a JSON-RPC request to an extension process
    pub fn send_request(
        stdin: &mut ChildStdin,
        method: &str,
        params: serde_json::Value,
        id: u64,
    ) -> Result<(), String> {
        let request_str = Self::serialize_request(method, params, id)?;
        
        // Write request followed by newline
        stdin
            .write_all(request_str.as_bytes())
            .map_err(|e| format!("Failed to write request: {}", e))?;
        
        stdin
            .write_all(b"\n")
            .map_err(|e| format!("Failed to write newline: {}", e))?;
        
        stdin
            .flush()
            .map_err(|e| format!("Failed to flush stdin: {}", e))?;
        
        Ok(())
    }
    
    /// Reads a JSON-RPC response from an extension process
    pub fn read_response(stdout: &mut BufReader<ChildStdout>) -> Result<JsonRpcResponse, String> {
        let mut response_str = String::new();
        
        stdout
            .read_line(&mut response_str)
            .map_err(|e| format!("Failed to read response: {}", e))?;
        
        if response_str.is_empty() {
            return Err("Extension process closed unexpectedly".to_string());
        }
        
        let response = Self::deserialize_response(&response_str)?;
        Self::validate_response(&response)?;
        
        Ok(response)
    }
    
    /// Performs a complete request-response cycle
    pub fn call(
        stdin: &mut ChildStdin,
        stdout: &mut BufReader<ChildStdout>,
        method: &str,
        params: serde_json::Value,
        id: u64,
    ) -> Result<JsonRpcResponse, String> {
        Self::send_request(stdin, method, params, id)?;
        Self::read_response(stdout)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_serialize_request() {
        let result = JsonRpcProtocol::serialize_request(
            "execute",
            serde_json::json!({"test": "value"}),
            1,
        );
        
        assert!(result.is_ok());
        let request_str = result.unwrap();
        assert!(request_str.contains("\"jsonrpc\":\"2.0\""));
        assert!(request_str.contains("\"method\":\"execute\""));
        assert!(request_str.contains("\"id\":1"));
    }
    
    #[test]
    fn test_deserialize_response() {
        let response_str = r#"{"jsonrpc":"2.0","result":{"success":true},"id":1}"#;
        let result = JsonRpcProtocol::deserialize_response(response_str);
        
        assert!(result.is_ok());
        let response = result.unwrap();
        assert_eq!(response.jsonrpc, "2.0");
        assert_eq!(response.id, 1);
        assert!(response.result.is_some());
        assert!(response.error.is_none());
    }
    
    #[test]
    fn test_create_success_response() {
        let response = JsonRpcProtocol::create_success_response(
            serde_json::json!({"success": true}),
            1,
        );
        
        assert_eq!(response.jsonrpc, "2.0");
        assert_eq!(response.id, 1);
        assert!(response.result.is_some());
        assert!(response.error.is_none());
    }
    
    #[test]
    fn test_create_error_response() {
        let response = JsonRpcProtocol::create_error_response(-32600, "Invalid request", 1);
        
        assert_eq!(response.jsonrpc, "2.0");
        assert_eq!(response.id, 1);
        assert!(response.result.is_none());
        assert!(response.error.is_some());
        
        let error = response.error.unwrap();
        assert_eq!(error.code, -32600);
        assert_eq!(error.message, "Invalid request");
    }
    
    #[test]
    fn test_validate_request() {
        let valid_request = JsonRpcRequest {
            jsonrpc: "2.0".to_string(),
            method: "execute".to_string(),
            params: serde_json::json!({}),
            id: 1,
        };
        
        assert!(JsonRpcProtocol::validate_request(&valid_request).is_ok());
        
        let invalid_request = JsonRpcRequest {
            jsonrpc: "1.0".to_string(),
            method: "execute".to_string(),
            params: serde_json::json!({}),
            id: 1,
        };
        
        assert!(JsonRpcProtocol::validate_request(&invalid_request).is_err());
    }
    
    #[test]
    fn test_validate_response() {
        let valid_response = JsonRpcResponse {
            jsonrpc: "2.0".to_string(),
            result: Some(serde_json::json!({})),
            error: None,
            id: 1,
        };
        
        assert!(JsonRpcProtocol::validate_response(&valid_response).is_ok());
        
        let invalid_response = JsonRpcResponse {
            jsonrpc: "2.0".to_string(),
            result: Some(serde_json::json!({})),
            error: Some(JsonRpcError {
                code: -1,
                message: "error".to_string(),
                data: None,
            }),
            id: 1,
        };
        
        assert!(JsonRpcProtocol::validate_response(&invalid_response).is_err());
    }
}
