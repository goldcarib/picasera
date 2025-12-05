import React, { useState, useEffect } from 'react';
import { X, User, Trash2, Image as ImageIcon } from 'lucide-react';
import { Person, Face } from '../../types';
import { useTauri } from '../../hooks';
import { convertFileSrc } from '@tauri-apps/api/core';

interface PersonProfileProps {
  person: Person;
  onClose: () => void;
  onPhotoClick?: (photoPath: string) => void;
  onPersonDeleted?: () => void;
  onFaceUntagged?: () => void;
}

export const PersonProfile: React.FC<PersonProfileProps> = ({
  person,
  onClose,
  onPhotoClick,
  onPersonDeleted,
  onFaceUntagged,
}) => {
  const [faces, setFaces] = useState<Face[]>([]);
  const [loading, setLoading] = useState(false);
  const [hoveredFaceId, setHoveredFaceId] = useState<string | null>(null);
  
  const { getFacesByPerson, removeFaceTag, deletePerson } = useTauri();

  useEffect(() => {
    loadFaces();
  }, [person.id]);

  const loadFaces = async () => {
    try {
      setLoading(true);
      const personFaces = await getFacesByPerson(person.id) as Face[];
      setFaces(personFaces);
    } catch (error) {
      console.error('Failed to load faces:', error);
      setFaces([]);
    } finally {
      setLoading(false);
    }
  };

  const handleRemoveTag = async (faceId: string) => {
    if (!confirm('Remove this face tag?')) {
      return;
    }

    try {
      await removeFaceTag(faceId);
      
      // Reload faces
      await loadFaces();
      
      // Notify parent
      if (onFaceUntagged) {
        onFaceUntagged();
      }
    } catch (error) {
      console.error('Failed to remove tag:', error);
      alert(`Failed to remove tag: ${error instanceof Error ? error.message : 'Unknown error'}`);
    }
  };

  const handleDeletePerson = async () => {
    if (!confirm(`Delete "${person.name}" and remove all their face tags?\n\nThis will not delete the photos, only the person record and tags.`)) {
      return;
    }

    try {
      await deletePerson(person.id);
      
      // Notify parent
      if (onPersonDeleted) {
        onPersonDeleted();
      }
      
      // Close the profile
      onClose();
    } catch (error) {
      console.error('Failed to delete person:', error);
      alert(`Failed to delete person: ${error instanceof Error ? error.message : 'Unknown error'}`);
    }
  };

  const handlePhotoClick = (photoPath: string) => {
    if (onPhotoClick) {
      onPhotoClick(photoPath);
    }
  };

  // Group faces by photo
  const facesByPhoto = faces.reduce((acc, face) => {
    if (!acc[face.photo_path]) {
      acc[face.photo_path] = [];
    }
    acc[face.photo_path].push(face);
    return acc;
  }, {} as Record<string, Face[]>);

  const photoCount = Object.keys(facesByPhoto).length;

  return (
    <div className="fixed inset-0 bg-black/50 backdrop-blur-sm z-50 flex items-center justify-center p-4">
      <div className="bg-gray-900/95 backdrop-blur-md rounded-xl shadow-2xl border border-white/10 max-w-5xl w-full max-h-[85vh] flex flex-col">
        {/* Header */}
        <div className="flex items-center justify-between p-6 border-b border-white/10">
          <div className="flex items-center gap-4">
            <div className="p-3 bg-blue-500/20 rounded-full">
              <User className="w-8 h-8 text-blue-400" />
            </div>
            <div>
              <h2 className="text-2xl font-semibold text-white">{person.name}</h2>
              <p className="text-sm text-gray-400 mt-1">
                {person.face_count} {person.face_count === 1 ? 'face' : 'faces'} in {photoCount} {photoCount === 1 ? 'photo' : 'photos'}
              </p>
            </div>
          </div>
          <div className="flex items-center gap-2">
            <button
              onClick={handleDeletePerson}
              className="p-2 hover:bg-red-500/20 text-red-400 hover:text-red-300 rounded-lg transition-colors"
              aria-label="Delete person"
              title="Delete person"
            >
              <Trash2 className="w-5 h-5" />
            </button>
            <button
              onClick={onClose}
              className="p-2 hover:bg-white/10 rounded-lg transition-colors"
              aria-label="Close"
            >
              <X className="w-6 h-6 text-gray-400" />
            </button>
          </div>
        </div>

        {/* Content */}
        <div className="flex-1 overflow-y-auto p-6">
          {loading ? (
            <div className="flex items-center justify-center py-12">
              <div className="animate-spin rounded-full h-12 w-12 border-b-2 border-white"></div>
            </div>
          ) : faces.length === 0 ? (
            <div className="flex flex-col items-center justify-center py-12 text-gray-400">
              <ImageIcon className="w-16 h-16 mb-4 opacity-50" />
              <p className="text-lg">No faces found for this person</p>
            </div>
          ) : (
            <div className="grid grid-cols-2 sm:grid-cols-3 md:grid-cols-4 lg:grid-cols-5 gap-4">
              {Object.entries(facesByPhoto).map(([photoPath, photoFaces]) => {
                const imageUrl = convertFileSrc(photoPath);
                const filename = photoPath.split(/[\\/]/).pop() || '';
                
                return (
                  <div key={photoPath} className="space-y-2">
                    {/* Photo thumbnail */}
                    <div
                      className="relative group cursor-pointer rounded-lg overflow-hidden border border-white/10 hover:border-white/30 transition-all aspect-square bg-gray-800"
                      onClick={() => handlePhotoClick(photoPath)}
                    >
                      <img
                        src={imageUrl}
                        alt={filename}
                        className="w-full h-full object-cover"
                      />
                      
                      {/* Face count badge */}
                      {photoFaces.length > 1 && (
                        <div className="absolute top-2 right-2 px-2 py-1 bg-black/80 backdrop-blur-sm rounded text-xs text-white font-medium">
                          {photoFaces.length} faces
                        </div>
                      )}
                      
                      {/* Hover overlay */}
                      <div className="absolute inset-0 bg-black/0 group-hover:bg-black/40 transition-colors flex items-center justify-center opacity-0 group-hover:opacity-100">
                        <span className="text-white text-sm font-medium">View Photo</span>
                      </div>
                    </div>
                    
                    {/* Face thumbnails */}
                    <div className="flex flex-wrap gap-1">
                      {photoFaces.map((face) => (
                        <div
                          key={face.id}
                          className="relative group"
                          onMouseEnter={() => setHoveredFaceId(face.id)}
                          onMouseLeave={() => setHoveredFaceId(null)}
                        >
                          <div className="w-12 h-12 rounded border border-white/20 overflow-hidden bg-gray-800">
                            <img
                              src={imageUrl}
                              alt=""
                              className="w-full h-full object-cover"
                              style={{
                                objectPosition: `${(face.bbox.x + face.bbox.width / 2) / 100}% ${(face.bbox.y + face.bbox.height / 2) / 100}%`,
                              }}
                            />
                          </div>
                          
                          {/* Remove button on hover */}
                          {hoveredFaceId === face.id && (
                            <button
                              onClick={(e) => {
                                e.stopPropagation();
                                handleRemoveTag(face.id);
                              }}
                              className="absolute -top-1 -right-1 p-1 bg-red-500 hover:bg-red-600 rounded-full shadow-lg transition-colors"
                              aria-label="Remove tag"
                            >
                              <X className="w-3 h-3 text-white" />
                            </button>
                          )}
                        </div>
                      ))}
                    </div>
                  </div>
                );
              })}
            </div>
          )}
        </div>

        {/* Footer */}
        <div className="flex items-center justify-between p-6 border-t border-white/10 bg-gray-900/50">
          <p className="text-sm text-gray-400">
            Created {new Date(person.created_at * 1000).toLocaleDateString()}
          </p>
          <button
            onClick={onClose}
            className="px-4 py-2 bg-gray-700 hover:bg-gray-600 text-white rounded-lg transition-colors"
          >
            Close
          </button>
        </div>
      </div>
    </div>
  );
};
