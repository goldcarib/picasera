import React from 'react';
import { open } from '@tauri-apps/plugin-dialog';
import type { SettingsField } from '../../types/extensions';

interface FieldRendererProps {
  field: SettingsField;
  value: any;
  error?: string;
  onChange: (value: any) => void;
}

export const FieldRenderer: React.FC<FieldRendererProps> = ({
  field,
  value,
  error,
  onChange,
}) => {
  const handleFolderBrowse = async () => {
    try {
      const selected = await open({
        directory: true,
        multiple: false,
      });
      if (selected) {
        onChange(selected);
      }
    } catch (error) {
      console.error('Failed to open folder picker:', error);
    }
  };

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
            className="w-full px-3 py-2 bg-gray-700 text-white rounded-lg border border-gray-600 focus:border-blue-500 focus:outline-none"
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
            value={value ?? ''}
            onChange={(e) => {
              const val = e.target.value;
              onChange(val === '' ? undefined : Number(val));
            }}
            min={field.min}
            max={field.max}
            placeholder={field.placeholder}
            className="w-full px-3 py-2 bg-gray-700 text-white rounded-lg border border-gray-600 focus:border-blue-500 focus:outline-none"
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
              className="flex-1 px-3 py-2 bg-gray-700 text-white rounded-lg border border-gray-600 focus:border-blue-500 focus:outline-none"
            />
            <button
              type="button"
              onClick={handleFolderBrowse}
              className="px-4 py-2 bg-gray-600 hover:bg-gray-500 text-white rounded-lg transition-colors"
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
        <div className="flex items-start gap-3">
          <input
            type="checkbox"
            checked={value || false}
            onChange={(e) => onChange(e.target.checked)}
            className="mt-1 w-4 h-4 rounded border-gray-600 bg-gray-700 text-blue-600 focus:ring-blue-500"
          />
          <div className="flex-1">
            <label className="text-sm text-gray-300 cursor-pointer">
              {field.label}
            </label>
            {field.description && (
              <p className="text-xs text-gray-400 mt-0.5">{field.description}</p>
            )}
          </div>
          {error && <p className="text-xs text-red-400 mt-1">{error}</p>}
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
            className="w-full px-3 py-2 bg-gray-700 text-white rounded-lg border border-gray-600 focus:border-blue-500 focus:outline-none"
          />
          {field.description && (
            <p className="text-xs text-gray-400 mt-1">{field.description}</p>
          )}
          {error && <p className="text-xs text-red-400 mt-1">{error}</p>}
        </div>
      );
  }
};
