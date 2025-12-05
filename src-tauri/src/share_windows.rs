// Windows-specific sharing implementation using Windows.ApplicationModel.DataTransfer
// This provides access to the native Windows 10+ Share dialog

#[cfg(target_os = "windows")]
use std::path::Path;

#[cfg(target_os = "windows")]
#[tauri::command]
pub fn share_photo_windows(path: String) -> Result<(), String> {
    use std::process::Command;
    
    // Validate the path exists
    let photo_path = Path::new(&path);
    if !photo_path.exists() {
        return Err(format!("Photo file not found: {}", path));
    }
    
    // Use PowerShell to invoke the Windows Share dialog
    // This requires Windows 10 or later
    let powershell_script = format!(
        r#"
        Add-Type -AssemblyName System.Runtime.WindowsRuntime
        $asTaskGeneric = ([System.WindowsRuntimeSystemExtensions].GetMethods() | Where-Object {{ $_.Name -eq 'AsTask' -and $_.GetParameters().Count -eq 1 -and $_.GetParameters()[0].ParameterType.Name -eq 'IAsyncOperation`1' }})[0]
        Function Await($WinRtTask, $ResultType) {{
            $asTask = $asTaskGeneric.MakeGenericMethod($ResultType)
            $netTask = $asTask.Invoke($null, @($WinRtTask))
            $netTask.Wait(-1) | Out-Null
            $netTask.Result
        }}
        
        [Windows.ApplicationModel.DataTransfer.DataTransferManager,Windows.ApplicationModel.DataTransfer,ContentType=WindowsRuntime] | Out-Null
        [Windows.Storage.StorageFile,Windows.Storage,ContentType=WindowsRuntime] | Out-Null
        
        $file = Await ([Windows.Storage.StorageFile]::GetFileFromPathAsync("{}")) ([Windows.Storage.StorageFile])
        
        $dataPackage = [Windows.ApplicationModel.DataTransfer.DataPackage]::new()
        $dataPackage.Properties.Title = "Share Photo"
        $dataPackage.SetStorageItems(@($file))
        
        [Windows.ApplicationModel.DataTransfer.DataTransferManager]::ShowShareUI()
        "#,
        path.replace("\\", "\\\\")
    );
    
    // Execute PowerShell script
    let output = Command::new("powershell")
        .args(["-NoProfile", "-Command", &powershell_script])
        .output()
        .map_err(|e| format!("Failed to execute PowerShell: {}", e))?;
    
    if !output.status.success() {
        let error = String::from_utf8_lossy(&output.stderr);
        return Err(format!("Failed to open share dialog: {}", error));
    }
    
    Ok(())
}

// Fallback for non-Windows platforms
#[cfg(not(target_os = "windows"))]
#[tauri::command]
pub fn share_photo_windows(_path: String) -> Result<(), String> {
    Err("Windows share dialog is only available on Windows 10+".to_string())
}
