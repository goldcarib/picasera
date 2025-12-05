export interface Extension {
  id: string;
  name: string;
  version: string;
  description: string;
  author: string;
  entry_point: string;
  min_app_version: string;
  permissions: Permission[];
  ui_hooks: UiHook[];
  settings_schema: string | null;
  is_builtin: boolean;
  is_enabled: boolean;
}

// Permission types match Rust enum variants
export type Permission =
  | 'ReadPhotos'
  | 'WritePhotos'
  | 'ReadMetadata'
  | 'WriteMetadata'
  | 'CreatePhotos'
  | 'DeletePhotos'
  | 'NetworkAccess'
  | { FileSystemAccess: string };

export interface UiHook {
  hook_type: 'menu' | 'toolbar' | 'context_menu' | 'settings_panel' | 'gallery_view' | 'gallery_toolbar' | 'viewer_toolbar';
  location?: string | null;
  label: string;
  icon?: string | null;
  selection?: 'none' | 'single' | 'multiple' | null;
}

export interface ExtensionInput {
  photos: PhotoInfo[];
  settings?: any;
  action?: string;
  output_dir?: string;
}

export interface PhotoInfo {
  path: string;
  metadata: PhotoMetadata;
}

export interface PhotoMetadata {
  width: number;
  height: number;
  date_created: number;
  exif?: any;
}

export interface ExtensionOutput {
  success: boolean;
  message?: string;
  created_files: string[];
  modified_files: string[];
  data?: any;
}

export interface ExtensionExecution {
  extensionId: string;
  progress: number;
  status: string;
  startTime: number;
}

export interface JsonRpcRequest {
  jsonrpc: string;
  method: string;
  params: any;
  id: number;
}

export interface JsonRpcResponse {
  jsonrpc: string;
  result?: any;
  error?: JsonRpcError;
  id: number;
}

export interface JsonRpcError {
  code: number;
  message: string;
  data?: any;
}

// Settings Schema Types
export interface SettingsSchema {
  fields: SettingsField[];
}

export interface SettingsField {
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
