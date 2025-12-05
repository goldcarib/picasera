import React, { useState, useEffect, useRef } from 'react';
import { useTauri } from '../../hooks/useTauri';
import { X, Tag, Check } from 'lucide-react';

interface ManualObjectTaggingProps {
  photoPath: string;
  imageWidth: number;
  imageHeight: number;
  onTagAdded: () => void;
  onClose: () => void;
}

interface BoundingBox {
  x: number;
  y: number;
  width: number;
  height: number;
}

export const ManualObjectTagging: React.FC<ManualObjectTaggingProps> = ({
  photoPath,
  imageWidth,
  imageHeight,
  onTagAdded,
  onClose,
}) => {
  const [isDrawing, setIsDrawing] = useState(false);
  const [startPoint, setStartPoint] = useState<{ x: number; y: number } | null>(null);
  const [currentBox, setCurrentBox] = useState<BoundingBox | null>(null);
  const [objectClass, setObjectClass] = useState('');
  const [suggestions, setSuggestions] = useState<string[]>([]);
  const [allClasses, setAllClasses] = useState<string[]>([]);
  const [showSuggestions, setShowSuggestions] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [processing, setProcessing] = useState(false);
  
  const overlayRef = useRef<HTMLDivElement>(null);
  const inputRef = useRef<HTMLInputElement>(null);

  const { getObjectClasses, addManualTag } = useTauri();

  useEffect(() => {
    loadObjectClasses();
  }, []);

  useEffect(() => {
    if (objectClass.trim()) {
      const query = objectClass.toLowerCase();
      const filtered = allClasses.filter(cls => 
        cls.toLowerCase().includes(query)
      ).slice(0, 10);
      setSuggestions(filtered);
      setShowSuggestions(filtered.length > 0);
    } else {
      setSuggestions([]);
      setShowSuggestions(false);
    }
  }, [objectClass, allClasses]);

  const loadObjectClasses = async () => {
    try {
      const classes = await getObjectClasses();
      setAllClasses(classes);
    } catch (err) {
      console.error('Failed to load object classes:', err);
    }
  };

  const handleMouseDown = (e: React.MouseEvent<HTMLDivElement>) => {
    if (!overlayRef.current) return;
    
    const rect = overlayRef.current.getBoundingClientRect();
    const x = ((e.clientX - rect.left) / rect.width) * imageWidth;
    const y = ((e.clientY - rect.top) / rect.height) * imageHeight;
    
    setIsDrawing(true);
    setStartPoint({ x, y });
    setCurrentBox(null);
  };

  const handleMouseMove = (e: React.MouseEvent<HTMLDivElement>) => {
    if (!isDrawing || !startPoint || !overlayRef.current) return;
    
    const rect = overlayRef.current.getBoundingClientRect();
    const x = ((e.clientX - rect.left) / rect.width) * imageWidth;
    const y = ((e.clientY - rect.top) / rect.height) * imageHeight;
    
    const box: BoundingBox = {
      x: Math.min(startPoint.x, x),
      y: Math.min(startPoint.y, y),
      width: Math.abs(x - startPoint.x),
      height: Math.abs(y - startPoint.y),
    };
    
    setCurrentBox(box);
  };

  const handleMouseUp = () => {
    if (isDrawing && currentBox && currentBox.width > 10 && currentBox.height > 10) {
      setIsDrawing(false);
      // Keep the box and focus on input
      inputRef.current?.focus();
    } else {
      // Box too small, cancel
      setIsDrawing(false);
      setStartPoint(null);
      setCurrentBox(null);
    }
  };

  const handleSubmit = async () => {
    if (!currentBox || !objectClass.trim()) {
      setError('Please draw a box and enter an object class');
      return;
    }

    try {
      setProcessing(true);
      setError(null);
      
      await addManualTag(
        photoPath,
        objectClass.trim(),
        currentBox.x,
        currentBox.y,
        currentBox.width,
        currentBox.height,
        1.0 // Manual tags have 100% confidence
      );
      
      // Reset state
      setCurrentBox(null);
      setStartPoint(null);
      setObjectClass('');
      setShowSuggestions(false);
      
      onTagAdded();
    } catch (err) {
      setError('Failed to add tag');
      console.error('Failed to add manual tag:', err);
    } finally {
      setProcessing(false);
    }
  };

  const handleCancel = () => {
    setCurrentBox(null);
    setStartPoint(null);
    setObjectClass('');
    setShowSuggestions(false);
    setError(null);
  };

  const handleSelectSuggestion = (suggestion: string) => {
    setObjectClass(suggestion);
    setShowSuggestions(false);
    inputRef.current?.focus();
  };

  const handleKeyPress = (e: React.KeyboardEvent) => {
    if (e.key === 'Enter' && !showSuggestions) {
      handleSubmit();
    } else if (e.key === 'Escape') {
      if (showSuggestions) {
        setShowSuggestions(false);
      } else if (currentBox) {
        handleCancel();
      } else {
        onClose();
      }
    }
  };

  return (
    <div className="absolute inset-0 z-20">
      {/* Drawing overlay */}
      <div
        ref={overlayRef}
        className="absolute inset-0 cursor-crosshair"
        onMouseDown={handleMouseDown}
        onMouseMove={handleMouseMove}
        onMouseUp={handleMouseUp}
      >
        {/* Current bounding box */}
        {currentBox && (
          <div
            className="absolute border-2 border-blue-500 bg-blue-500 bg-opacity-20"
            style={{
              left: `${(currentBox.x / imageWidth) * 100}%`,
              top: `${(currentBox.y / imageHeight) * 100}%`,
              width: `${(currentBox.width / imageWidth) * 100}%`,
              height: `${(currentBox.height / imageHeight) * 100}%`,
            }}
          />
        )}
      </div>

      {/* Instructions */}
      <div className="absolute top-4 left-1/2 transform -translate-x-1/2 bg-black bg-opacity-75 text-white px-4 py-2 rounded-lg text-sm">
        {!currentBox ? (
          <span>Click and drag to draw a bounding box around an object</span>
        ) : (
          <span>Enter the object class name below</span>
        )}
      </div>

      {/* Close button */}
      <button
        onClick={onClose}
        className="absolute top-4 right-4 p-2 bg-black bg-opacity-50 text-white rounded-full hover:bg-opacity-70 transition-all"
        title="Close manual tagging"
      >
        <X className="w-5 h-5" />
      </button>

      {/* Input panel */}
      {currentBox && (
        <div className="absolute bottom-4 left-1/2 transform -translate-x-1/2 bg-white dark:bg-gray-800 rounded-lg shadow-lg p-4 w-96">
          <div className="flex items-center space-x-2 mb-3">
            <Tag className="w-5 h-5 text-blue-600" />
            <h3 className="font-semibold text-gray-900 dark:text-white">
              Add Object Tag
            </h3>
          </div>

          {error && (
            <div className="mb-3 p-2 bg-red-100 dark:bg-red-900 border border-red-400 text-red-700 dark:text-red-300 rounded text-sm">
              {error}
            </div>
          )}

          <div className="relative mb-3">
            <input
              ref={inputRef}
              type="text"
              value={objectClass}
              onChange={(e) => setObjectClass(e.target.value)}
              onKeyDown={handleKeyPress}
              placeholder="Enter object class (e.g., person, car, dog)..."
              className="w-full px-3 py-2 border border-gray-300 dark:border-gray-600 rounded bg-white dark:bg-gray-700 text-gray-900 dark:text-white placeholder-gray-500 dark:placeholder-gray-400 focus:ring-2 focus:ring-blue-500 focus:border-transparent"
              autoFocus
            />

            {/* Suggestions dropdown */}
            {showSuggestions && suggestions.length > 0 && (
              <div className="absolute z-10 w-full mt-1 bg-white dark:bg-gray-700 border border-gray-300 dark:border-gray-600 rounded-md shadow-lg max-h-48 overflow-y-auto">
                {suggestions.map((suggestion) => (
                  <button
                    key={suggestion}
                    onClick={() => handleSelectSuggestion(suggestion)}
                    className="w-full px-3 py-2 text-left hover:bg-gray-100 dark:hover:bg-gray-600 text-gray-900 dark:text-white capitalize"
                  >
                    {suggestion}
                  </button>
                ))}
              </div>
            )}
          </div>

          <div className="flex space-x-2">
            <button
              onClick={handleSubmit}
              disabled={!objectClass.trim() || processing}
              className="flex-1 flex items-center justify-center space-x-2 px-4 py-2 bg-blue-600 text-white rounded hover:bg-blue-700 disabled:bg-gray-300 disabled:cursor-not-allowed transition-colors"
            >
              <Check className="w-4 h-4" />
              <span>{processing ? 'Adding...' : 'Add Tag'}</span>
            </button>
            <button
              onClick={handleCancel}
              disabled={processing}
              className="px-4 py-2 bg-gray-200 dark:bg-gray-700 text-gray-900 dark:text-white rounded hover:bg-gray-300 dark:hover:bg-gray-600 disabled:opacity-50 transition-colors"
            >
              Cancel
            </button>
          </div>

          <div className="mt-3 text-xs text-gray-500 dark:text-gray-400">
            <div>Box: {currentBox.width.toFixed(0)} × {currentBox.height.toFixed(0)} px</div>
            <div>Position: ({currentBox.x.toFixed(0)}, {currentBox.y.toFixed(0)})</div>
          </div>
        </div>
      )}
    </div>
  );
};
