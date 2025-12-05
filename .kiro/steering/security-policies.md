---
inclusion: always
---
# Security Policies

## Overview

Picasero is a local-first desktop application that handles sensitive user data (personal photos). Security must be built into every layer while maintaining performance and usability.

## Core Security Principles

1. **Local-Only Data**: All user data remains on the local machine. No network requests except for updates.
2. **Least Privilege**: Request only necessary filesystem permissions.
3. **Input Validation**: Validate and sanitize all user inputs and file paths.
4. **Secure Defaults**: Fail closed, not open.
5. **Defense in Depth**: Multiple layers of security controls.

## Tauri Security Configuration

### Allowlist Configuration

**tauri.conf.json must restrict capabilities:**

```json
{
  "tauri": {
    "allowlist": {
      "all": false,
      "fs": {
        "all": false,
        "readFile": true,
        "writeFile": true,
        "readDir": true,
        "scope": ["$APPDATA/**", "$RESOURCE/**"]
      },
      "dialog": {
        "all": false,
        "open": true,
        "save": true
      },
      "path": {
        "all": true
      },
      "shell": {
        "all": false,
        "open": false
      },
      "protocol": {
        "all": false,
        "asset": true,
        "assetScope": ["$APPDATA/**"]
      }
    }
  }
}
```

### Content Security Policy (CSP)

**Enforce strict CSP in tauri.conf.json:**

```json
{
  "tauri": {
    "security": {
      "csp": "default-src 'self'; img-src 'self' asset: https://asset.localhost; style-src 'self' 'unsafe-inline'"
    }
  }
}
```

## Path Traversal Prevention

### Rust Backend

**CRITICAL: Always validate and canonicalize paths**

```rust
use std::path::{Path, PathBuf};

/// Validates that a path is safe to access
fn validate_path(path: &str) -> Result<PathBuf, String> {
    let path_buf = PathBuf::from(path);
    
    // Canonicalize to resolve symlinks and relative paths
    let canonical = path_buf.canonicalize()
        .map_err(|e| format!("Invalid path: {}", e))?;
    
    // Additional validation: ensure path doesn't contain suspicious patterns
    let path_str = canonical.to_string_lossy();
    if path_str.contains("..") {
        return Err("Path traversal detected".to_string());
    }
    
    Ok(canonical)
}

#[tauri::command]
fn read_photo(path: String) -> Result<Vec<u8>, String> {
    let safe_path = validate_path(&path)?;
    
    // Verify it's an image file
    if !is_supported_image(&safe_path) {
        return Err("Unsupported file type".to_string());
    }
    
    std::fs::read(safe_path)
        .map_err(|e| format!("Failed to read file: {}", e))
}
```

**NEVER trust user-provided paths directly:**

```rust
// BAD: Direct path usage
#[tauri::command]
fn read_file(path: String) -> Vec<u8> {
    std::fs::read(path).unwrap() // DANGEROUS!
}

// GOOD: Validated and canonicalized
#[tauri::command]
fn read_file(path: String) -> Result<Vec<u8>, String> {
    let safe_path = validate_path(&path)?;
    std::fs::read(safe_path)
        .map_err(|e| format!("Failed to read file: {}", e))
}
```

## Input Validation

### File Extension Validation

```rust
const ALLOWED_EXTENSIONS: &[&str] = &["jpg", "jpeg", "png", "webp", "heic", "avif", "tiff", "tif"];

fn is_supported_image(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| {
            let lower = ext.to_lowercase();
            ALLOWED_EXTENSIONS.contains(&lower.as_str())
        })
        .unwrap_or(false)
}

// Additional MIME type validation for extra security
fn validate_image_content(path: &Path) -> Result<(), String> {
    let file = std::fs::File::open(path)
        .map_err(|e| format!("Cannot open file: {}", e))?;
    
    // Use image crate to verify actual content
    image::io::Reader::new(std::io::BufReader::new(file))
        .with_guessed_format()
        .map_err(|e| format!("Invalid image format: {}", e))?
        .decode()
        .map_err(|e| format!("Cannot decode image: {}", e))?;
    
    Ok(())
}
```

### Frontend Input Sanitization

```typescript
// Sanitize user input for album names, search queries, etc.
export const sanitizeInput = (input: string): string => {
  return input
    .trim()
    .replace(/[<>:"\/\\|?*\x00-\x1F]/g, '') // Remove invalid filename chars
    .slice(0, 255); // Limit length
};

// Validate before sending to backend
export const createAlbum = async (name: string): Promise<void> => {
  const sanitized = sanitizeInput(name);
  
  if (sanitized.length === 0) {
    throw new Error('Album name cannot be empty');
  }
  
  if (sanitized.length > 100) {
    throw new Error('Album name too long');
  }
  
  await invoke('create_album', { name: sanitized });
};
```

## Data Storage Security

### Index File Protection

```rust
use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt;

/// Save index with restricted permissions
fn save_index(data: &IndexData, path: &Path) -> Result<(), String> {
    let json = serde_json::to_string_pretty(data)
        .map_err(|e| format!("Serialization failed: {}", e))?;
    
    // Write to temp file first
    let temp_path = path.with_extension("tmp");
    fs::write(&temp_path, json)
        .map_err(|e| format!("Write failed: {}", e))?;
    
    // Set restrictive permissions (Unix-like systems)
    #[cfg(unix)]
    fs::set_permissions(&temp_path, Permissions::from_mode(0o600))
        .map_err(|e| format!("Permission set failed: {}", e))?;
    
    // Atomic rename
    fs::rename(&temp_path, path)
        .map_err(|e| format!("Rename failed: {}", e))?;
    
    Ok(())
}
```

### Sensitive Data Handling

- **EXIF Data**: GPS coordinates and other metadata may be sensitive
  - Provide clear UI indication when EXIF data is displayed
  - Allow users to strip EXIF when exporting/sharing
  
- **File Paths**: May reveal user directory structure
  - Display relative paths in UI when possible
  - Never log full paths in production builds

## Dependency Security

### Rust Dependencies

```toml
# Cargo.toml - Pin versions and audit regularly
[dependencies]
tauri = "1.5"
serde = "1.0"
serde_json = "1.0"
walkdir = "2.4"
image = "0.24"

[dev-dependencies]
cargo-audit = "0.18"
```

**Run security audits regularly:**

```bash
cargo audit
cargo outdated
```

### Frontend Dependencies

```bash
# Check for vulnerabilities
npm audit
npm audit fix

# Keep dependencies updated
npm outdated
```

## Error Handling Security

### Don't Leak Sensitive Information

```rust
// BAD: Exposes internal paths and system details
#[tauri::command]
fn process_photo(path: String) -> Result<Photo, String> {
    let data = std::fs::read(&path).unwrap(); // Panics with full path
    // ...
}

// GOOD: Generic error messages for users
#[tauri::command]
fn process_photo(path: String) -> Result<Photo, String> {
    let safe_path = validate_path(&path)?;
    
    let data = std::fs::read(&safe_path)
        .map_err(|_| "Unable to read photo file".to_string())?;
    
    // Log detailed errors internally only
    #[cfg(debug_assertions)]
    eprintln!("Failed to read: {:?}", safe_path);
    
    // ...
}
```

## Build and Distribution Security

### Code Signing

- **macOS**: Sign with Apple Developer certificate
- **Windows**: Sign with Authenticode certificate
- **Linux**: Provide checksums and GPG signatures

### Update Security

```json
{
  "tauri": {
    "updater": {
      "active": true,
      "endpoints": ["https://releases.picasero.app/{{target}}/{{current_version}}"],
      "pubkey": "YOUR_PUBLIC_KEY_HERE"
    }
  }
}
```

- Use HTTPS for update endpoints
- Verify signatures before applying updates
- Implement rollback mechanism

## Development Security Practices

### Code Review Requirements

- [ ] All file paths validated and canonicalized
- [ ] No hardcoded secrets or API keys
- [ ] Error messages don't leak sensitive information
- [ ] Input validation on all user-provided data
- [ ] Tauri allowlist minimally scoped
- [ ] Dependencies audited for vulnerabilities
- [ ] No `unsafe` Rust code without justification and review

### Secrets Management

**NEVER commit:**
- Private keys
- API tokens
- Signing certificates
- Development credentials

**Use environment variables or secure vaults for:**
- Update server credentials
- Code signing certificates
- Analytics keys (if added later)

## Incident Response

### Security Issue Reporting

1. Create private security advisory on GitHub
2. Assess severity and impact
3. Develop and test fix
4. Release patch with security advisory
5. Notify users through update mechanism

### Logging and Monitoring

```rust
// Log security-relevant events (development only)
#[cfg(debug_assertions)]
fn log_security_event(event: &str, details: &str) {
    eprintln!("[SECURITY] {}: {}", event, details);
}

// Examples:
// - Failed path validation attempts
// - Unsupported file type access attempts
// - Permission errors
```

## Compliance Considerations

### Privacy

- No telemetry or analytics by default
- If added, must be opt-in with clear disclosure
- No data leaves user's machine without explicit action

### Data Retention

- Users control all data
- Provide clear uninstall process that removes all app data
- Document what data is stored and where

## Security Checklist for New Features

- [ ] Threat model documented
- [ ] Input validation implemented
- [ ] Path traversal prevention verified
- [ ] Error handling doesn't leak information
- [ ] Tauri allowlist updated minimally
- [ ] Dependencies audited
- [ ] Security review completed
- [ ] Tests include security scenarios
