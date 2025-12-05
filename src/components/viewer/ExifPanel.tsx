import React from 'react';
import { Camera, Info, MapPin, X, Image as ImageIcon, FileText, Tag as TagIcon } from 'lucide-react';
import { Photo } from '../../types';
import { VIEWER_Z_INDEX } from './zIndexConstants';
import { TagChip } from '../tags/TagChip';

interface ExifPanelProps {
  photo: Photo;
  onClose: () => void;
  isVisible?: boolean;
  onTagClick?: (tagName: string) => void;
}

export const ExifPanel: React.FC<ExifPanelProps> = ({ photo, onClose, isVisible = true, onTagClick }) => {
  const exif = photo.exif;
  const tags = photo.tags || [];
  
  // Format file size
  const formatFileSize = (bytes: number): string => {
    if (bytes < 1024) return `${bytes} B`;
    if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
    return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
  };

  // Format date
  const formatDate = (timestamp: number): string => {
    const date = new Date(timestamp * 1000);
    return date.toLocaleDateString('en-US', { 
      year: 'numeric', 
      month: 'long', 
      day: 'numeric',
      hour: '2-digit',
      minute: '2-digit'
    });
  };

  const hasCamera = exif?.camera_make || exif?.camera_model;
  const hasSettings = exif?.iso || exif?.aperture || exif?.shutter_speed || exif?.focal_length;
  const hasGPS = exif?.gps_latitude && exif?.gps_longitude;
  const hasAnyExifData = hasCamera || hasSettings || hasGPS;
  const hasTags = tags.length > 0;

  return (
    <div 
      className={`absolute right-4 top-20 max-h-[calc(100vh-10rem)] w-80 bg-black/40 backdrop-blur-xl border border-white/10 rounded-xl p-5 overflow-y-auto shadow-2xl transition-all duration-300 ease-out ${
        isVisible ? 'translate-x-0 opacity-100' : 'translate-x-8 opacity-0'
      }`}
      style={{ zIndex: VIEWER_Z_INDEX.MODAL_CONTENT }}
    >
      <div className="flex items-center justify-between mb-6">
        <h3 className="text-lg font-semibold flex items-center gap-2 text-white">
          <Info className="w-5 h-5" />
          Photo Info
        </h3>
        <button
          onClick={onClose}
          className="p-1 hover:bg-white/10 rounded transition-colors text-white"
        >
          <X className="w-5 h-5" />
        </button>
      </div>

      <div className="space-y-6">
        {/* Basic File Info - Always shown */}
        <div>
          <h4 className="text-sm font-semibold text-gray-400 mb-3 flex items-center gap-2">
            <ImageIcon className="w-4 h-4" />
            Image Details
          </h4>
          <div className="space-y-2 text-sm">
            <div>
              <span className="text-gray-500">Dimensions:</span>
              <span className="ml-2 text-white">{photo.width} × {photo.height} px</span>
            </div>
            <div>
              <span className="text-gray-500">File Size:</span>
              <span className="ml-2 text-white">{formatFileSize(photo.size)}</span>
            </div>
            <div>
              <span className="text-gray-500">Date Created:</span>
              <span className="ml-2 text-white">{formatDate(photo.date_created)}</span>
            </div>
            {photo.is_raw && photo.raw_format && (
              <div>
                <span className="text-gray-500">Format:</span>
                <span className="ml-2 text-white">{photo.raw_format}</span>
              </div>
            )}
          </div>
        </div>

        {/* Camera Info */}
        {hasCamera && (
          <div>
            <h4 className="text-sm font-semibold text-gray-400 mb-3 flex items-center gap-2">
              <Camera className="w-4 h-4" />
              Camera
            </h4>
            <div className="space-y-2 text-sm">
              {exif?.camera_make && (
                <div>
                  <span className="text-gray-500">Make:</span>
                  <span className="ml-2 text-white">{exif.camera_make}</span>
                </div>
              )}
              {exif?.camera_model && (
                <div>
                  <span className="text-gray-500">Model:</span>
                  <span className="ml-2 text-white">{exif.camera_model}</span>
                </div>
              )}
            </div>
          </div>
        )}

        {/* Camera Settings */}
        {hasSettings && (
          <div>
            <h4 className="text-sm font-semibold text-gray-400 mb-3">Settings</h4>
            <div className="space-y-2 text-sm">
              {exif?.iso && (
                <div>
                  <span className="text-gray-500">ISO:</span>
                  <span className="ml-2 text-white">{exif.iso}</span>
                </div>
              )}
              {exif?.aperture && (
                <div>
                  <span className="text-gray-500">Aperture:</span>
                  <span className="ml-2 text-white">f/{exif.aperture}</span>
                </div>
              )}
              {exif?.shutter_speed && (
                <div>
                  <span className="text-gray-500">Shutter:</span>
                  <span className="ml-2 text-white">{exif.shutter_speed}s</span>
                </div>
              )}
              {exif?.focal_length && (
                <div>
                  <span className="text-gray-500">Focal Length:</span>
                  <span className="ml-2 text-white">{exif.focal_length}</span>
                </div>
              )}
            </div>
          </div>
        )}

        {/* GPS Location */}
        {hasGPS && (
          <div>
            <h4 className="text-sm font-semibold text-gray-400 mb-3 flex items-center gap-2">
              <MapPin className="w-4 h-4" />
              Location
            </h4>
            <div className="space-y-2 text-sm">
              <div>
                <span className="text-gray-500">Latitude:</span>
                <span className="ml-2 text-white">{exif?.gps_latitude}</span>
              </div>
              <div>
                <span className="text-gray-500">Longitude:</span>
                <span className="ml-2 text-white">{exif?.gps_longitude}</span>
              </div>
            </div>
          </div>
        )}

        {/* Tags Section */}
        <div>
          <h4 className="text-sm font-semibold text-gray-400 mb-3 flex items-center gap-2">
            <TagIcon className="w-4 h-4" />
            Tags
          </h4>
          {hasTags ? (
            <div className="flex flex-wrap gap-2">
              {tags.map((tag) => (
                <TagChip
                  key={tag.id}
                  tag={tag.name}
                  category={tag.category}
                  size="small"
                  onClick={onTagClick ? () => onTagClick(tag.name) : undefined}
                />
              ))}
            </div>
          ) : (
            <p className="text-sm text-gray-500 italic">No tags</p>
          )}
        </div>

        {/* No additional EXIF data message */}
        {!hasAnyExifData && (
          <div className="mt-4 p-3 bg-gray-800/50 rounded-lg border border-gray-700">
            <p className="text-sm text-gray-400 flex items-center gap-2">
              <FileText className="w-4 h-4" />
              No additional EXIF metadata found in this image.
            </p>
          </div>
        )}
      </div>
    </div>
  );
};
