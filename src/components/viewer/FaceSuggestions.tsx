import React, { useState, useEffect } from 'react';
import { X, Check, UserPlus, Sparkles } from 'lucide-react';
import { SimilarFace } from '../../types';
import { useTauri } from '../../hooks';
import { convertFileSrc } from '@tauri-apps/api/core';

interface FaceSuggestionsProps {
  targetFaceId: string;
  personName: string;
  similarityThreshold?: number;
  onBatchTag?: (faceIds: string[], personName: string) => void;
  onClose?: () => void;
  visible?: boolean;
}

export const FaceSuggestions: React.FC<FaceSuggestionsProps> = ({
  targetFaceId,
  personName,
  similarityThreshold = 0.7,
  onBatchTag,
  onClose,
  visible = true,
}) => {
  const [similarFaces, setSimilarFaces] = useState<SimilarFace[]>([]);
  const [selectedFaceIds, setSelectedFaceIds] = useState<Set<string>>(new Set());
  const [loading, setLoading] = useState(false);
  const [tagging, setTagging] = useState(false);
  
  const { getSimilarFaces, tagFace } = useTauri();

  // Load similar faces when component mounts or target changes
  useEffect(() => {
    if (visible && targetFaceId) {
      loadSimilarFaces();
    }
  }, [targetFaceId, similarityThreshold, visible]);

  const loadSimilarFaces = async () => {
    try {
      setLoading(true);
      
      // Get similar faces from backend
      const similar = await getSimilarFaces(targetFaceId, similarityThreshold) as SimilarFace[];
      
      // Filter out faces that are already tagged
      const untaggedFaces = similar.filter((face: SimilarFace) => !face.person_id);
      
      setSimilarFaces(untaggedFaces);
      
      // Auto-select all faces by default
      setSelectedFaceIds(new Set(untaggedFaces.map((f: SimilarFace) => f.id)));
    } catch (error) {
      console.error('Failed to load similar faces:', error);
      setSimilarFaces([]);
    } finally {
      setLoading(false);
    }
  };

  const toggleFaceSelection = (faceId: string) => {
    setSelectedFaceIds(prev => {
      const newSet = new Set(prev);
      if (newSet.has(faceId)) {
        newSet.delete(faceId);
      } else {
        newSet.add(faceId);
      }
      return newSet;
    });
  };

  const handleSelectAll = () => {
    setSelectedFaceIds(new Set(similarFaces.map(f => f.id)));
  };

  const handleDeselectAll = () => {
    setSelectedFaceIds(new Set());
  };

  const handleBatchTag = async () => {
    if (selectedFaceIds.size === 0) return;
    
    try {
      setTagging(true);
      
      // Tag each selected face
      const faceIdsArray = Array.from(selectedFaceIds);
      for (const faceId of faceIdsArray) {
        await tagFace(faceId, personName);
      }
      
      // Notify parent
      if (onBatchTag) {
        onBatchTag(faceIdsArray, personName);
      }
      
      // Close the suggestions panel
      if (onClose) {
        onClose();
      }
    } catch (error) {
      console.error('Failed to batch tag faces:', error);
      alert(`Failed to tag faces: ${error instanceof Error ? error.message : 'Unknown error'}`);
    } finally {
      setTagging(false);
    }
  };

  const handleReject = (faceId: string) => {
    // Remove from suggestions
    setSimilarFaces(prev => prev.filter(f => f.id !== faceId));
    
    // Remove from selection if selected
    setSelectedFaceIds(prev => {
      const newSet = new Set(prev);
      newSet.delete(faceId);
      return newSet;
    });
  };

  if (!visible || loading) {
    return null;
  }

  if (similarFaces.length === 0) {
    return null;
  }

  return (
    <div className="fixed inset-0 bg-black/50 backdrop-blur-sm z-50 flex items-center justify-center p-4">
      <div className="bg-gray-900/95 backdrop-blur-md rounded-xl shadow-2xl border border-white/10 max-w-4xl w-full max-h-[80vh] flex flex-col">
        {/* Header */}
        <div className="flex items-center justify-between p-6 border-b border-white/10">
          <div className="flex items-center gap-3">
            <div className="p-2 bg-blue-500/20 rounded-lg">
              <Sparkles className="w-6 h-6 text-blue-400" />
            </div>
            <div>
              <h2 className="text-xl font-semibold text-white">Similar Faces Found</h2>
              <p className="text-sm text-gray-400 mt-1">
                Found {similarFaces.length} similar {similarFaces.length === 1 ? 'face' : 'faces'} to tag as <span className="text-white font-medium">{personName}</span>
              </p>
            </div>
          </div>
          <button
            onClick={onClose}
            className="p-2 hover:bg-white/10 rounded-lg transition-colors"
            aria-label="Close"
          >
            <X className="w-6 h-6 text-gray-400" />
          </button>
        </div>

        {/* Face grid */}
        <div className="flex-1 overflow-y-auto p-6">
          <div className="grid grid-cols-2 sm:grid-cols-3 md:grid-cols-4 gap-4">
            {similarFaces.map((face) => {
              const isSelected = selectedFaceIds.has(face.id);
              const imageUrl = convertFileSrc(face.photo_path);
              
              return (
                <div
                  key={face.id}
                  className={`relative group cursor-pointer rounded-lg overflow-hidden border-2 transition-all ${
                    isSelected
                      ? 'border-blue-500 shadow-lg shadow-blue-500/20'
                      : 'border-white/10 hover:border-white/30'
                  }`}
                  onClick={() => toggleFaceSelection(face.id)}
                >
                  {/* Face thumbnail */}
                  <div className="aspect-square bg-gray-800 relative overflow-hidden">
                    <img
                      src={imageUrl}
                      alt=""
                      className="w-full h-full object-cover"
                      style={{
                        objectPosition: `${(face.bbox.x + face.bbox.width / 2) / 100}% ${(face.bbox.y + face.bbox.height / 2) / 100}%`,
                      }}
                    />
                    
                    {/* Selection overlay */}
                    {isSelected && (
                      <div className="absolute inset-0 bg-blue-500/20 flex items-center justify-center">
                        <div className="p-2 bg-blue-500 rounded-full">
                          <Check className="w-6 h-6 text-white" />
                        </div>
                      </div>
                    )}
                    
                    {/* Reject button */}
                    <button
                      onClick={(e) => {
                        e.stopPropagation();
                        handleReject(face.id);
                      }}
                      className="absolute top-2 right-2 p-1.5 bg-red-500/80 hover:bg-red-500 rounded-full opacity-0 group-hover:opacity-100 transition-opacity"
                      aria-label="Reject suggestion"
                    >
                      <X className="w-4 h-4 text-white" />
                    </button>
                  </div>
                  
                  {/* Similarity score */}
                  <div className="absolute bottom-2 left-2 px-2 py-1 bg-black/80 backdrop-blur-sm rounded text-xs text-white font-medium">
                    {Math.round(face.similarity * 100)}% match
                  </div>
                </div>
              );
            })}
          </div>
        </div>

        {/* Footer */}
        <div className="flex items-center justify-between p-6 border-t border-white/10 bg-gray-900/50">
          <div className="flex items-center gap-2">
            <button
              onClick={handleSelectAll}
              className="px-3 py-1.5 text-sm text-gray-400 hover:text-white hover:bg-white/10 rounded-lg transition-colors"
            >
              Select All
            </button>
            <button
              onClick={handleDeselectAll}
              className="px-3 py-1.5 text-sm text-gray-400 hover:text-white hover:bg-white/10 rounded-lg transition-colors"
            >
              Deselect All
            </button>
            <span className="text-sm text-gray-500 ml-2">
              {selectedFaceIds.size} of {similarFaces.length} selected
            </span>
          </div>
          
          <div className="flex items-center gap-3">
            <button
              onClick={onClose}
              className="px-4 py-2 text-sm text-gray-400 hover:text-white hover:bg-white/10 rounded-lg transition-colors"
            >
              Skip
            </button>
            <button
              onClick={handleBatchTag}
              disabled={selectedFaceIds.size === 0 || tagging}
              className="px-6 py-2 bg-blue-500 hover:bg-blue-600 disabled:bg-gray-700 disabled:cursor-not-allowed text-white rounded-lg transition-colors flex items-center gap-2 font-medium"
            >
              {tagging ? (
                <>
                  <div className="animate-spin rounded-full h-4 w-4 border-b-2 border-white"></div>
                  Tagging...
                </>
              ) : (
                <>
                  <UserPlus className="w-4 h-4" />
                  Tag {selectedFaceIds.size} {selectedFaceIds.size === 1 ? 'Face' : 'Faces'}
                </>
              )}
            </button>
          </div>
        </div>
      </div>
    </div>
  );
};
