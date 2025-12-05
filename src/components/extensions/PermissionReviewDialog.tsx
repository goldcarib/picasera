import React from 'react';
import { Shield, AlertTriangle, X } from 'lucide-react';
import type { Extension, Permission } from '../../types/extensions';

interface PermissionReviewDialogProps {
  extension: Extension;
  onApprove: () => void;
  onDeny: () => void;
}

const getPermissionDescription = (permission: Permission): { title: string; description: string; risk: 'low' | 'medium' | 'high' } => {
  if (typeof permission === 'string') {
    switch (permission) {
      case 'ReadPhotos':
        return {
          title: 'Read Photos',
          description: 'Access and read your photo files',
          risk: 'low',
        };
      case 'WritePhotos':
        return {
          title: 'Write Photos',
          description: 'Modify existing photo files',
          risk: 'high',
        };
      case 'ReadMetadata':
        return {
          title: 'Read Metadata',
          description: 'Access photo metadata (EXIF, location, etc.)',
          risk: 'low',
        };
      case 'WriteMetadata':
        return {
          title: 'Write Metadata',
          description: 'Modify photo metadata',
          risk: 'medium',
        };
      case 'CreatePhotos':
        return {
          title: 'Create Photos',
          description: 'Create new photo files',
          risk: 'medium',
        };
      case 'DeletePhotos':
        return {
          title: 'Delete Photos',
          description: 'Delete photo files',
          risk: 'high',
        };
      case 'NetworkAccess':
        return {
          title: 'Network Access',
          description: 'Access the internet',
          risk: 'high',
        };
      default:
        return {
          title: permission,
          description: 'Unknown permission',
          risk: 'medium',
        };
    }
  } else {
    return {
      title: 'File System Access',
      description: `Access files in: ${permission.FileSystemAccess}`,
      risk: 'high',
    };
  }
};

const getRiskColor = (risk: 'low' | 'medium' | 'high') => {
  switch (risk) {
    case 'low':
      return 'text-green-400 bg-green-500/20';
    case 'medium':
      return 'text-yellow-400 bg-yellow-500/20';
    case 'high':
      return 'text-red-400 bg-red-500/20';
  }
};

export const PermissionReviewDialog: React.FC<PermissionReviewDialogProps> = ({
  extension,
  onApprove,
  onDeny,
}) => {
  const hasHighRiskPermissions = extension.permissions.some(
    p => getPermissionDescription(p).risk === 'high'
  );
  
  return (
    <div className="fixed inset-0 bg-black/50 flex items-center justify-center z-50">
      <div className="bg-neutral-900 rounded-lg shadow-xl w-full max-w-2xl border border-white/10 max-h-[90vh] overflow-hidden flex flex-col">
        {/* Header */}
        <div className="flex items-center justify-between p-6 border-b border-white/10">
          <div className="flex items-center gap-3">
            <Shield className="w-6 h-6 text-blue-400" />
            <div>
              <h2 className="text-lg font-semibold text-white">
                Permission Request
              </h2>
              <p className="text-sm text-white/60 mt-0.5">
                {extension.name} v{extension.version}
              </p>
            </div>
          </div>
          <button
            onClick={onDeny}
            className="p-1 hover:bg-white/10 rounded transition-colors"
          >
            <X className="w-5 h-5 text-white/60" />
          </button>
        </div>
        
        {/* Content */}
        <div className="flex-1 overflow-y-auto p-6">
          {hasHighRiskPermissions && (
            <div className="mb-6 p-4 rounded-lg bg-red-500/10 border border-red-500/20 flex items-start gap-3">
              <AlertTriangle className="w-5 h-5 text-red-400 flex-shrink-0 mt-0.5" />
              <div>
                <p className="text-red-400 font-medium">High Risk Permissions</p>
                <p className="text-sm text-red-300/80 mt-1">
                  This extension requests permissions that could modify or delete your photos.
                  Only approve if you trust the extension author.
                </p>
              </div>
            </div>
          )}
          
          <div className="mb-4">
            <p className="text-white/80">
              <span className="font-medium">{extension.name}</span> is requesting the following permissions:
            </p>
          </div>
          
          <div className="space-y-3">
            {extension.permissions.map((permission, index) => {
              const { title, description, risk } = getPermissionDescription(permission);
              
              return (
                <div
                  key={index}
                  className="p-4 rounded-lg bg-white/5 border border-white/10"
                >
                  <div className="flex items-start justify-between">
                    <div className="flex-1">
                      <h3 className="font-medium text-white">{title}</h3>
                      <p className="text-sm text-white/60 mt-1">{description}</p>
                    </div>
                    <span className={`px-2 py-1 rounded text-xs font-medium ${getRiskColor(risk)}`}>
                      {risk.toUpperCase()}
                    </span>
                  </div>
                </div>
              );
            })}
          </div>
          
          <div className="mt-6 p-4 rounded-lg bg-white/5">
            <h3 className="font-medium text-white mb-2">Extension Information</h3>
            <div className="space-y-1 text-sm">
              <div className="flex justify-between">
                <span className="text-white/60">Author:</span>
                <span className="text-white">{extension.author}</span>
              </div>
              <div className="flex justify-between">
                <span className="text-white/60">Version:</span>
                <span className="text-white">{extension.version}</span>
              </div>
              <div className="flex justify-between">
                <span className="text-white/60">Type:</span>
                <span className="text-white">
                  {extension.is_builtin ? 'Built-in' : 'Third-party'}
                </span>
              </div>
            </div>
          </div>
        </div>
        
        {/* Footer */}
        <div className="p-6 border-t border-white/10 flex items-center justify-end gap-3">
          <button
            onClick={onDeny}
            className="px-4 py-2 rounded bg-white/10 hover:bg-white/20 text-white transition-colors"
          >
            Deny
          </button>
          <button
            onClick={onApprove}
            className="px-4 py-2 rounded bg-blue-500 hover:bg-blue-600 text-white transition-colors"
          >
            Approve and Enable
          </button>
        </div>
      </div>
    </div>
  );
};
