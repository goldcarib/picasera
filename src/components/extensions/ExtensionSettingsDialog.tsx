import React, { useState, useEffect } from 'react';
import { X } from 'lucide-react';
import type { Extension, SettingsSchema } from '../../types/extensions';
import { FieldRenderer } from './FieldRenderer';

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
  
  // Initialize with defaults from schema
  useEffect(() => {
    const defaults: Record<string, any> = {};
    schema.fields.forEach(field => {
      if (field.default !== undefined) {
        defaults[field.key] = field.default;
      }
    });
    setSettings(defaults);
  }, [schema]);
  
  const handleFieldChange = (key: string, value: any) => {
    setSettings(prev => ({ ...prev, [key]: value }));
    // Clear error for this field when user makes a change
    if (errors[key]) {
      setErrors(prev => {
        const newErrors = { ...prev };
        delete newErrors[key];
        return newErrors;
      });
    }
  };
  
  const validateSettings = (): boolean => {
    const newErrors: Record<string, string> = {};
    
    schema.fields.forEach(field => {
      const value = settings[field.key];
      
      // Check required fields
      if (field.required && (value === undefined || value === null || value === '')) {
        newErrors[field.key] = `${field.label} is required`;
        return;
      }
      
      // Validate number fields
      if (field.type === 'number' && value !== undefined && value !== null && value !== '') {
        const numValue = Number(value);
        if (isNaN(numValue)) {
          newErrors[field.key] = 'Must be a valid number';
        } else {
          if (field.min !== undefined && numValue < field.min) {
            newErrors[field.key] = `Must be at least ${field.min}`;
          }
          if (field.max !== undefined && numValue > field.max) {
            newErrors[field.key] = `Must be at most ${field.max}`;
          }
        }
      }
    });
    
    setErrors(newErrors);
    return Object.keys(newErrors).length === 0;
  };
  
  const handleSubmit = (e: React.FormEvent) => {
    e.preventDefault();
    
    if (validateSettings()) {
      // Clean up settings - remove undefined values
      const cleanedSettings: Record<string, any> = {};
      Object.entries(settings).forEach(([key, value]) => {
        if (value !== undefined && value !== null && value !== '') {
          cleanedSettings[key] = value;
        }
      });
      
      onSubmit(cleanedSettings);
    }
  };
  
  const handleCancel = () => {
    onCancel();
  };
  
  // Close on Escape key
  useEffect(() => {
    const handleEscape = (e: KeyboardEvent) => {
      if (e.key === 'Escape') {
        handleCancel();
      }
    };
    
    document.addEventListener('keydown', handleEscape);
    return () => document.removeEventListener('keydown', handleEscape);
  }, []);
  
  return (
    <>
      {/* Backdrop */}
      <div 
        className="fixed inset-0 bg-black/60 z-50"
        onClick={handleCancel}
      />
      
      {/* Dialog */}
      <div className="fixed inset-0 flex items-center justify-center z-50 pointer-events-none">
        <div 
          className="bg-gray-800 rounded-lg shadow-2xl w-full max-w-md mx-4 pointer-events-auto border border-gray-700"
          onClick={(e) => e.stopPropagation()}
        >
          {/* Header */}
          <div className="flex items-center justify-between px-6 py-4 border-b border-gray-700">
            <div>
              <h2 className="text-xl font-semibold text-white">
                {extension.name}
              </h2>
              <p className="text-sm text-gray-400 mt-1">
                Configure settings for {photoCount} photo{photoCount !== 1 ? 's' : ''}
              </p>
            </div>
            <button
              onClick={handleCancel}
              className="p-1 hover:bg-gray-700 rounded-lg transition-colors text-gray-400 hover:text-white"
              aria-label="Close"
            >
              <X className="w-5 h-5" />
            </button>
          </div>
          
          {/* Form */}
          <form onSubmit={handleSubmit}>
            <div className="px-6 py-4 space-y-4 max-h-[60vh] overflow-y-auto">
              {schema.fields.map(field => (
                <FieldRenderer
                  key={field.key}
                  field={field}
                  value={settings[field.key]}
                  error={errors[field.key]}
                  onChange={(value) => handleFieldChange(field.key, value)}
                />
              ))}
            </div>
            
            {/* Footer */}
            <div className="flex gap-3 px-6 py-4 border-t border-gray-700">
              <button
                type="button"
                onClick={handleCancel}
                className="flex-1 px-4 py-2 bg-gray-700 hover:bg-gray-600 text-white rounded-lg transition-colors"
              >
                Cancel
              </button>
              <button
                type="submit"
                className="flex-1 px-4 py-2 bg-blue-600 hover:bg-blue-500 text-white rounded-lg transition-colors font-medium"
              >
                Convert
              </button>
            </div>
          </form>
        </div>
      </div>
    </>
  );
};
