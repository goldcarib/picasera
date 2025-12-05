import React, { useState, useEffect } from 'react';
import { ObjectDetection } from '../../types';
import { useTauri } from '../../hooks/useTauri';
import { Tag, X } from 'lucide-react';

interface ObjectOverlayProps {
  photoPath: string;
  imageWidth: number;
  imageHeight: number;
  showOverlay: boolean;
  onToggleOverlay: () => void;
}

export const ObjectOverlay: React.FC<ObjectOverlayProps> = ({
  photoPath,
  imageWidth,
  imageHeight,
  showOverlay,
}) => {
  const [detections, setDetections] = useState<ObjectDetection[]>([]);
  const [hoveredDetection, setHoveredDetection] = useState<string | null>(null);

  const { loadDetections, removeObjectTag } = useTauri();

  useEffect(() => {
    if (showOverlay) {
      loadDetectionsForPhoto();
    }
  }, [photoPath, showOverlay]);

  const loadDetectionsForPhoto = async () => {
    try {
      const result = await loadDetections(photoPath) as ObjectDetection[];
      setDetections(result);
    } catch (err) {
      console.error('Failed to load detections:', err);
    }
  };

  const handleRemoveDetection = async (detectionId: string) => {
    try {
      await removeObjectTag(detectionId);
      await loadDetectionsForPhoto();
    } catch (err) {
      console.error('Failed to remove detection:', err);
    }
  };

  const getConfidenceColor = (confidence: number): string => {
    if (confidence >= 0.8) return 'border-green-400 bg-green-400/10';
    if (confidence >= 0.6) return 'border-yellow-400 bg-yellow-400/10';
    return 'border-red-400 bg-red-400/10';
  };

  const getConfidenceBadgeColor = (confidence: number): string => {
    if (confidence >= 0.8) return 'bg-green-500';
    if (confidence >= 0.6) return 'bg-yellow-500';
    return 'bg-red-500';
  };

  const getBoundingBoxStyle = (detection: ObjectDetection) => {
    return {
      left: `${(detection.bbox.x / imageWidth) * 100}%`,
      top: `${(detection.bbox.y / imageHeight) * 100}%`,
      width: `${(detection.bbox.width / imageWidth) * 100}%`,
      height: `${(detection.bbox.height / imageHeight) * 100}%`,
    };
  };

  // Don't render anything if overlay is not shown
  if (!showOverlay) {
    return null;
  }

  return (
    <div className="absolute inset-0 pointer-events-none">
      {/* Bounding boxes */}
      {detections.map((detection) => {
        const isHovered = hoveredDetection === detection.id;
        
        return (
          <div key={detection.id}>
            {/* Bounding box */}
            <div
              className={`absolute border-2 transition-all duration-200 pointer-events-auto cursor-pointer ${
                getConfidenceColor(detection.confidence)
              } ${isHovered ? 'border-4' : ''}`}
              style={getBoundingBoxStyle(detection)}
              onMouseEnter={() => setHoveredDetection(detection.id)}
              onMouseLeave={() => setHoveredDetection(null)}
            />

            {/* Label and info tooltip */}
            {isHovered && (
              <div
                className="absolute pointer-events-auto z-30"
                style={{
                  left: `${(detection.bbox.x / imageWidth) * 100}%`,
                  top: `${((detection.bbox.y + detection.bbox.height) / imageHeight) * 100 + 1}%`,
                }}
              >
                <div className="bg-black/95 backdrop-blur-md rounded-lg shadow-2xl border border-white/20 p-3 min-w-[200px]">
                  {/* Header with class name and confidence */}
                  <div className="flex items-center justify-between mb-2">
                    <div className="flex items-center gap-2">
                      {detection.is_manual && (
                        <span title="Manual tag">
                          <Tag className="w-3 h-3 text-blue-400" />
                        </span>
                      )}
                      <span className="text-white font-medium capitalize">
                        {detection.class_name}
                      </span>
                    </div>
                    <span
                      className={`px-2 py-0.5 rounded-full text-xs text-white ${getConfidenceBadgeColor(
                        detection.confidence
                      )}`}
                    >
                      {(detection.confidence * 100).toFixed(0)}%
                    </span>
                  </div>

                  {/* Details */}
                  <div className="text-xs text-gray-300 space-y-1 mb-2">
                    <div>Type: {detection.is_manual ? 'Manual' : 'Automatic'}</div>
                    <div>Position: ({detection.bbox.x.toFixed(0)}, {detection.bbox.y.toFixed(0)})</div>
                    <div>Size: {detection.bbox.width.toFixed(0)} × {detection.bbox.height.toFixed(0)}</div>
                  </div>

                  {/* Remove button */}
                  <button
                    onClick={() => handleRemoveDetection(detection.id)}
                    className="w-full flex items-center justify-center gap-2 px-3 py-1.5 bg-red-500/20 hover:bg-red-500/30 text-red-400 rounded transition-colors text-xs"
                  >
                    <X className="w-3 h-3" />
                    Remove
                  </button>
                </div>
              </div>
            )}
          </div>
        );
      })}

      {/* No detections message - only show if no detections found */}
      {detections.length === 0 && (
        <div className="absolute bottom-4 left-4 px-4 py-2 bg-black/75 text-white rounded-lg text-sm">
          No objects detected. Run detection from Settings.
        </div>
      )}
    </div>
  );
};
