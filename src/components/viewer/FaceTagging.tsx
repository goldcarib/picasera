import React, { useState, useEffect, useRef } from 'react';
import { X, Check, User } from 'lucide-react';
import { Face, Person, BoundingBox } from '../../types';
import { useTauri } from '../../hooks';
import { FaceSuggestions } from './FaceSuggestions';

interface FaceTaggingProps {
  photoPath: string;
  faces: Face[];
  people: Person[];
  imageWidth: number;
  imageHeight: number;
  containerWidth: number;
  containerHeight: number;
  onFaceTagged?: (faceId: string, personName: string) => void;
  onFaceUntagged?: (faceId: string) => void;
  visible?: boolean;
}

export const FaceTagging: React.FC<FaceTaggingProps> = ({
  faces,
  people,
  imageWidth,
  imageHeight,
  containerWidth,
  containerHeight,
  onFaceTagged,
  onFaceUntagged,
  visible = true,
}) => {
  const [selectedFaceId, setSelectedFaceId] = useState<string | null>(null);
  const [tagInput, setTagInput] = useState('');
  const [filteredPeople, setFilteredPeople] = useState<Person[]>([]);
  const [showSuggestions, setShowSuggestions] = useState(false);
  const [hoveredFaceId, setHoveredFaceId] = useState<string | null>(null);
  const [showSimilarFaces, setShowSimilarFaces] = useState(false);
  const [lastTaggedFaceId, setLastTaggedFaceId] = useState<string | null>(null);
  const [lastTaggedPersonName, setLastTaggedPersonName] = useState<string>('');
  const inputRef = useRef<HTMLInputElement>(null);
  
  const { tagFace, removeFaceTag } = useTauri();

  // Calculate scale factors to map face coordinates to display coordinates
  const scaleX = containerWidth / imageWidth;
  const scaleY = containerHeight / imageHeight;
  const scale = Math.min(scaleX, scaleY);
  
  // Calculate offset to center the image
  const displayWidth = imageWidth * scale;
  const displayHeight = imageHeight * scale;
  const offsetX = (containerWidth - displayWidth) / 2;
  const offsetY = (containerHeight - displayHeight) / 2;

  // Filter people based on input
  useEffect(() => {
    if (tagInput.trim()) {
      const query = tagInput.toLowerCase();
      const filtered = people.filter(person =>
        person.name.toLowerCase().includes(query)
      );
      setFilteredPeople(filtered);
      setShowSuggestions(true);
    } else {
      setFilteredPeople([]);
      setShowSuggestions(false);
    }
  }, [tagInput, people]);

  // Focus input when a face is selected
  useEffect(() => {
    if (selectedFaceId && inputRef.current) {
      inputRef.current.focus();
    }
  }, [selectedFaceId]);

  const handleFaceClick = (face: Face) => {
    if (selectedFaceId === face.id) {
      // Clicking the same face again closes the input
      setSelectedFaceId(null);
      setTagInput('');
      setShowSuggestions(false);
    } else {
      // Select this face for tagging
      setSelectedFaceId(face.id);
      
      // Pre-fill with existing tag if any
      if (face.person_id) {
        const person = people.find(p => p.id === face.person_id);
        setTagInput(person?.name || '');
      } else {
        setTagInput('');
      }
    }
  };

  const handleTagSubmit = async (personName?: string) => {
    if (!selectedFaceId) return;
    
    const name = personName || tagInput.trim();
    if (!name) return;

    try {
      await tagFace(selectedFaceId, name);
      
      // Notify parent
      if (onFaceTagged) {
        onFaceTagged(selectedFaceId, name);
      }
      
      // Store info for showing similar faces
      setLastTaggedFaceId(selectedFaceId);
      setLastTaggedPersonName(name);
      
      // Reset input state
      setSelectedFaceId(null);
      setTagInput('');
      setShowSuggestions(false);
      
      // Show similar faces dialog
      setShowSimilarFaces(true);
    } catch (error) {
      console.error('Failed to tag face:', error);
      alert(`Failed to tag face: ${error instanceof Error ? error.message : 'Unknown error'}`);
    }
  };

  const handleRemoveTag = async (faceId: string) => {
    try {
      await removeFaceTag(faceId);
      
      // Notify parent
      if (onFaceUntagged) {
        onFaceUntagged(faceId);
      }
      
      // Reset state if this was the selected face
      if (selectedFaceId === faceId) {
        setSelectedFaceId(null);
        setTagInput('');
        setShowSuggestions(false);
      }
    } catch (error) {
      console.error('Failed to remove tag:', error);
      alert(`Failed to remove tag: ${error instanceof Error ? error.message : 'Unknown error'}`);
    }
  };

  const handleKeyDown = (e: React.KeyboardEvent) => {
    if (e.key === 'Enter') {
      e.preventDefault();
      handleTagSubmit();
    } else if (e.key === 'Escape') {
      setSelectedFaceId(null);
      setTagInput('');
      setShowSuggestions(false);
    }
  };

  const handleSuggestionClick = (personName: string) => {
    handleTagSubmit(personName);
  };

  const handleBatchTag = async (faceIds: string[], personName: string) => {
    // Notify parent for each tagged face
    if (onFaceTagged) {
      for (const faceId of faceIds) {
        onFaceTagged(faceId, personName);
      }
    }
    
    // Close the suggestions dialog
    setShowSimilarFaces(false);
  };

  const handleCloseSuggestions = () => {
    setShowSimilarFaces(false);
  };

  // Convert face bounding box to display coordinates
  const getBoundingBoxStyle = (bbox: BoundingBox): React.CSSProperties => {
    return {
      left: `${offsetX + bbox.x * scale}px`,
      top: `${offsetY + bbox.y * scale}px`,
      width: `${bbox.width * scale}px`,
      height: `${bbox.height * scale}px`,
    };
  };

  // Get person name for a face
  const getPersonName = (face: Face): string | null => {
    if (!face.person_id) return null;
    const person = people.find(p => p.id === face.person_id);
    return person?.name || null;
  };

  if (!visible || faces.length === 0) {
    return null;
  }

  return (
    <>
      <div className="absolute inset-0 pointer-events-none">
        {faces.map((face) => {
        const personName = getPersonName(face);
        const isSelected = selectedFaceId === face.id;
        const isHovered = hoveredFaceId === face.id;
        const isTagged = !!face.person_id;

        return (
          <div key={face.id}>
            {/* Face bounding box */}
            <div
              className={`absolute border-2 transition-all duration-200 pointer-events-auto cursor-pointer ${
                isSelected
                  ? 'border-blue-400 bg-blue-400/10'
                  : isHovered
                  ? 'border-white/80 bg-white/5'
                  : isTagged
                  ? 'border-green-400/60 bg-green-400/5'
                  : 'border-white/40 bg-white/5'
              }`}
              style={getBoundingBoxStyle(face.bbox)}
              onClick={() => handleFaceClick(face)}
              onMouseEnter={() => setHoveredFaceId(face.id)}
              onMouseLeave={() => setHoveredFaceId(null)}
            />

            {/* Person name label (shown when tagged and not editing) */}
            {personName && !isSelected && (
              <div
                className="absolute pointer-events-auto"
                style={{
                  left: `${offsetX + face.bbox.x * scale}px`,
                  top: `${offsetY + (face.bbox.y + face.bbox.height) * scale + 8}px`,
                }}
              >
                <div className="flex items-center gap-2 bg-green-500/90 backdrop-blur-sm text-white px-3 py-1.5 rounded-lg shadow-lg">
                  <User className="w-4 h-4" />
                  <span className="text-sm font-medium">{personName}</span>
                  <button
                    onClick={(e) => {
                      e.stopPropagation();
                      handleRemoveTag(face.id);
                    }}
                    className="hover:bg-white/20 rounded p-0.5 transition-colors"
                    aria-label="Remove tag"
                  >
                    <X className="w-3 h-3" />
                  </button>
                </div>
              </div>
            )}

            {/* Tag input (shown when face is selected) */}
            {isSelected && (
              <div
                className="absolute pointer-events-auto z-50"
                style={{
                  left: `${offsetX + face.bbox.x * scale}px`,
                  top: `${offsetY + (face.bbox.y + face.bbox.height) * scale + 8}px`,
                  minWidth: `${Math.max(200, face.bbox.width * scale)}px`,
                }}
              >
                <div className="bg-gray-900/95 backdrop-blur-md rounded-lg shadow-2xl border border-white/10 overflow-hidden">
                  <div className="flex items-center gap-2 p-3">
                    <User className="w-4 h-4 text-gray-400" />
                    <input
                      ref={inputRef}
                      type="text"
                      value={tagInput}
                      onChange={(e) => setTagInput(e.target.value)}
                      onKeyDown={handleKeyDown}
                      placeholder="Enter person's name..."
                      className="flex-1 bg-transparent text-white placeholder-gray-500 outline-none text-sm"
                    />
                    <button
                      onClick={() => handleTagSubmit()}
                      disabled={!tagInput.trim()}
                      className="p-1.5 bg-blue-500 hover:bg-blue-600 disabled:bg-gray-700 disabled:cursor-not-allowed rounded transition-colors"
                      aria-label="Confirm tag"
                    >
                      <Check className="w-4 h-4 text-white" />
                    </button>
                    <button
                      onClick={() => {
                        setSelectedFaceId(null);
                        setTagInput('');
                        setShowSuggestions(false);
                      }}
                      className="p-1.5 hover:bg-white/10 rounded transition-colors"
                      aria-label="Cancel"
                    >
                      <X className="w-4 h-4 text-gray-400" />
                    </button>
                  </div>

                  {/* Autocomplete suggestions */}
                  {showSuggestions && filteredPeople.length > 0 && (
                    <div className="border-t border-white/10 max-h-48 overflow-y-auto">
                      {filteredPeople.map((person) => (
                        <button
                          key={person.id}
                          onClick={() => handleSuggestionClick(person.name)}
                          className="w-full text-left px-4 py-2 hover:bg-white/10 transition-colors flex items-center justify-between group"
                        >
                          <span className="text-sm text-white">{person.name}</span>
                          <span className="text-xs text-gray-500 group-hover:text-gray-400">
                            {person.face_count} {person.face_count === 1 ? 'photo' : 'photos'}
                          </span>
                        </button>
                      ))}
                    </div>
                  )}
                </div>
              </div>
            )}
          </div>
        );
      })}
      </div>

      {/* Similar faces suggestions dialog */}
      {showSimilarFaces && lastTaggedFaceId && (
        <FaceSuggestions
          targetFaceId={lastTaggedFaceId}
          personName={lastTaggedPersonName}
          similarityThreshold={0.7}
          onBatchTag={handleBatchTag}
          onClose={handleCloseSuggestions}
          visible={showSimilarFaces}
        />
      )}
    </>
  );
};
