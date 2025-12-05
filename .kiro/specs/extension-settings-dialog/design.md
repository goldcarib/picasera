# Extension Settings Dialog - Design

## Overview

This feature adds a pre-execution settings dialog system that automatically generates UI forms from JSON schemas. When users invoke an extension, a React dialog collects configuration settings before passing them to the extension executable.

## Architecture

### Data Flow

```
User clicks extension
    ↓
Check if extension has settings-schema.json
    ↓
YES: Show ExtensionSettingsDialog
    ↓
User fills form and clicks OK
    ↓
Validate settings
    ↓
Pass settings to extension via ExtensionInput.settings
    ↓
Extension processes with settings
```

### Components

```
ExtensionToolbarButton
    ↓
ExtensionSettingsDialog (NEW)
    ├── Field renderers (string, number, select, folder, boolean)
    ├── Validation logic
    └── Folder picker integration
    ↓
Extension execution with settings
```

## Data Models

### Settings Schema Format

```typescript
interface SettingsSchema {
  fields: SettingsField[];
}

interface SettingsField {
  key: string;              // Field identifier (e.g., "format", "quality")
  label: string;            // Display label (e.g., "Output Format")
  type: 'string' | 'number' | 'boolean' | 'select' | 'folder';
  default?: any;            // Default value
  required?: boolean;       // Whether field is required
  description?: string;     // Help text shown below field
  options?: string[];       // For select type: available options
  min?: number;             // For number type: minimum value
  max?: number;             // For number type: maximum value
  placeholder?: string;     // Placeholder text for string inputs
}
```

### Example: Batch Converter Schema

```json
{
  "fields": [
    {
      "key": "format",
      "label": "Output Format",
      "type": "select",
      "options": ["jpeg", "png", "webp", "tiff", "bmp"],
      "default": "jpeg",
      "required": true,
      "description": "Image format for converted files"
    },
    {
      "key": "quality",
      "label": "Quality",
      "type": "number",
      "min": 1,
      "max": 100,
      "default": 90,
      "description": "JPEG quality (1-100, higher is better)"
    },
    {
      "key": "resize_width",
      "label": "Resize Width (optional)",
      "type": "number",
      "min": 1,
      "placeholder": "Leave empty to keep original size"
    },
    {
      "key": "output_folder",
      "label": "Output Folder",
      "type": "folder",
      "default": "source",
      "description": "Where to save converted files (source = same folder as originals)"
    }
  ]
}
```

## Component Design

### ExtensionSettingsDialog Component

```typescript
interface ExtensionSettingsDialogProps {
  extension: Extension;
  schema: SettingsSchema;
  photoCount: number;
  onSubmit: (settings: Record<string, any>) => void;
  onCancel: () => void;
}

export const ExtensionSettingsDialog: React.FC<ExtensionSettingsDialogProps> = ({
  extension,
  schema,
  photoCount,
  onSubmit,
  onCancel,
}) => {
  const [settings, setSettings] = useState<Record<string, any>>({});
  const [errors, setErrors] = useState<Record<string, string>>({});
  
  // Initialize with defaults
  useEffect(() => {
    const defaults: Record<string, any> = {};
    schema.fields.forEach(field => {
      if (field.default !== undefined) {
        defaults[field.key] = field.default;
      }
    });
    setSettings(defaults);
  }, [schema]);
  
  const handleSubmit = () => {
    // Validate all fields
    const newErrors: Record<string, string> = {};
    
    schema.fields.forEach(field => {
      if (field.required && !settings[field.key]) {
        newErrors[field.key] = `${field.label} is required`;
      }
      
      if (field.type === 'number' && settings[field.key] !== undefined) {
        const value = settings[field.key];
        if (field.min !== undefined && value < field.min) {
          newErrors[field.key] = `Must be at least ${field.min}`;
        }
        if (field.max !== undefined && value > field.max) {
          newErrors[field.key] = `Must be at most ${field.max}`;
        }
      }
    });
    
    if (Object.keys(newErrors).length > 0) {
      setErrors(newErrors);
      return;
    }
    
    onSubmit(settings);
  };
  
  return (
    <div className="fixed inset-0 bg-black/50 flex items-center justify-center z-50">
      <div className="bg-gray-800 rounded-lg p-6 w-full max-w-md">
        <h2 className="text-xl font-semibold text-white mb-4">
          {extension.name}
        </h2>
        
        <p className="text-sm text-gray-400 mb-4">
          Configure settings for {photoCount} photo{photoCount !== 1 ? 's' : ''}
        </p>
        
        <div className="space-y-4">
          {schema.fields.map(field => (
            <FieldRenderer
              key={field.key}
              field={field}
              value={settings[field.key]}
              error={errors[field.key]}
              onChange={(value) => {
                setSettings(prev => ({ ...prev, [field.key]: value }));
                setErrors(prev => ({ ...prev, [field.key]: '' }));
              }}
            />
          ))}
        </div>
        
        <div className="flex gap-3 mt-6">
          <button
            onClick={onCancel}
            className="flex-1 px-4 py-2 bg-gray-700 hover:bg-gray-600 text-white rounded-lg"
          >
            Cancel
          </button>
          <button
            onClick={handleSubmit}
            className="flex-1 px-4 py-2 bg-blue-600 hover:bg-blue-500 text-white rounded-lg"
          >
            Convert
          </button>
        </div>
      </div>
    </div>
  );
};
```

### Field Renderer Component

```typescript
interface FieldRendererProps {
  field: SettingsField;
  value: any;
  error?: string;
  onChange: (value: any) => void;
}

const FieldRenderer: React.FC<FieldRendererProps> = ({
  field,
  value,
  error,
  onChange,
}) => {
  switch (field.type) {
    case 'select':
      return (
        <div>
          <label className="block text-sm font-medium text-gray-300 mb-1">
            {field.label}
            {field.required && <span className="text-red-400 ml-1">*</span>}
          </label>
          <select
            value={value || ''}
            onChange={(e) => onChange(e.target.value)}
            className="w-full px-3 py-2 bg-gray-700 text-white rounded-lg"
          >
            {field.options?.map(option => (
              <option key={option} value={option}>
                {option.toUpperCase()}
              </option>
            ))}
          </select>
          {field.description && (
            <p className="text-xs text-gray-400 mt-1">{field.description}</p>
          )}
          {error && <p className="text-xs text-red-400 mt-1">{error}</p>}
        </div>
      );
      
    case 'number':
      return (
        <div>
          <label className="block text-sm font-medium text-gray-300 mb-1">
            {field.label}
            {field.required && <span className="text-red-400 ml-1">*</span>}
          </label>
          <input
            type="number"
            value={value || ''}
            onChange={(e) => onChange(Number(e.target.value))}
            min={field.min}
            max={field.max}
            placeholder={field.placeholder}
            className="w-full px-3 py-2 bg-gray-700 text-white rounded-lg"
          />
          {field.description && (
            <p className="text-xs text-gray-400 mt-1">{field.description}</p>
          )}
          {error && <p className="text-xs text-red-400 mt-1">{error}</p>}
        </div>
      );
      
    case 'folder':
      return (
        <div>
          <label className="block text-sm font-medium text-gray-300 mb-1">
            {field.label}
            {field.required && <span className="text-red-400 ml-1">*</span>}
          </label>
          <div className="flex gap-2">
            <input
              type="text"
              value={value || ''}
              onChange={(e) => onChange(e.target.value)}
              placeholder={field.placeholder || "Select folder..."}
              className="flex-1 px-3 py-2 bg-gray-700 text-white rounded-lg"
              readOnly
            />
            <button
              onClick={async () => {
                const { open } = await import('@tauri-apps/plugin-dialog');
                const selected = await open({
                  directory: true,
                  multiple: false,
                });
                if (selected) {
                  onChange(selected);
                }
              }}
              className="px-4 py-2 bg-gray-600 hover:bg-gray-500 text-white rounded-lg"
            >
              Browse
            </button>
          </div>
          {field.description && (
            <p className="text-xs text-gray-400 mt-1">{field.description}</p>
          )}
          {error && <p className="text-xs text-red-400 mt-1">{error}</p>}
        </div>
      );
      
    case 'boolean':
      return (
        <div className="flex items-center gap-2">
          <input
            type="checkbox"
            checked={value || false}
            onChange={(e) => onChange(e.target.checked)}
            className="w-4 h-4"
          />
          <label className="text-sm text-gray-300">
            {field.label}
          </label>
          {field.description && (
            <p className="text-xs text-gray-400">({field.description})</p>
          )}
        </div>
      );
      
    default: // string
      return (
        <div>
          <label className="block text-sm font-medium text-gray-300 mb-1">
            {field.label}
            {field.required && <span className="text-red-400 ml-1">*</span>}
          </label>
          <input
            type="text"
            value={value || ''}
            onChange={(e) => onChange(e.target.value)}
            placeholder={field.placeholder}
            className="w-full px-3 py-2 bg-gray-700 text-white rounded-lg"
          />
          {field.description && (
            <p className="text-xs text-gray-400 mt-1">{field.description}</p>
          )}
          {error && <p className="text-xs text-red-400 mt-1">{error}</p>}
        </div>
      );
  }
};
```

## Integration with Extension System

### Modified ExtensionToolbarButton Flow

```typescript
const handleExtensionAction = async (extensionId: string, action: string) => {
  const extension = extensions.find(e => e.id === extensionId);
  if (!extension) return;
  
  // Check if extension has settings schema
  const schema = await loadSettingsSchema(extensionId);
  
  if (schema) {
    // Show settings dialog
    setShowSettingsDialog(true);
    setCurrentExtension(extension);
    setCurrentSchema(schema);
  } else {
    // No settings needed, invoke immediately
    await invokeExtension(extensionId, action, photos);
  }
};

const handleSettingsSubmit = async (settings: Record<string, any>) => {
  setShowSettingsDialog(false);
  
  // Invoke extension with settings
  await invokeExtensionWithSettings(
    currentExtension.id,
    currentAction,
    photos,
    settings
  );
};
```

### Backend: Load Settings Schema

```rust
#[tauri::command]
fn get_extension_settings_schema(extension_id: String) -> Result<Option<Value>, String> {
    let manager = EXTENSION_MANAGER.lock().unwrap();
    
    if let Some(extension) = manager.get_extension(&extension_id) {
        let schema_path = extension.path.join("settings-schema.json");
        
        if schema_path.exists() {
            let content = std::fs::read_to_string(&schema_path)
                .map_err(|e| format!("Failed to read schema: {}", e))?;
            
            let schema: Value = serde_json::from_str(&content)
                .map_err(|e| format!("Invalid schema JSON: {}", e))?;
            
            Ok(Some(schema))
        } else {
            Ok(None)
        }
    } else {
        Err("Extension not found".to_string())
    }
}
```

## Testing Strategy

### Unit Tests
- Test schema parsing and validation
- Test field rendering for each type
- Test form validation logic
- Test default value initialization

### Integration Tests
- Test full flow: click extension → dialog → submit → extension runs
- Test with various schema configurations
- Test error handling for invalid schemas
- Test folder picker integration

### Manual Testing
- Test Batch Converter with all field types
- Test canceling dialog
- Test validation errors
- Test with 1 photo and multiple photos

## Implementation Plan

See tasks.md for detailed implementation steps.
