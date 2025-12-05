import React, { useState, useRef, useEffect } from 'react';
import { Check, X } from 'lucide-react';
import { VIEWER_Z_INDEX } from './zIndexConstants';

interface CropOverlayProps {
  imageWidth: number;
  imageHeight: number;
  onConfirm: (x: number, y: number, width: number, height: number) => void;
  onCancel: () => void;
}

export const CropOverlay: React.FC<CropOverlayProps> = ({
  imageWidth,
  imageHeight,
  onConfirm,
  onCancel,
}) => {
  const [cropRect, setCropRect] = useState({
    x: imageWidth * 0.1,
    y: imageHeight * 0.1,
    width: imageWidth * 0.8,
    height: imageHeight * 0.8,
  });
  const [dragging, setDragging] = useState<string | null>(null);
  const [dragStart, setDragStart] = useState({ x: 0, y: 0 });
  const overlayRef = useRef<HTMLDivElement>(null);

  const handleMouseDown = (e: React.MouseEvent, handle: string) => {
    e.preventDefault();
    e.stopPropagation();
    setDragging(handle);
    setDragStart({ x: e.clientX, y: e.clientY });
  };

  const handleMouseMove = (e: MouseEvent) => {
    if (!dragging || !overlayRef.current) return;

    const rect = overlayRef.current.getBoundingClientRect();
    const scaleX = imageWidth / rect.width;
    const scaleY = imageHeight / rect.height;
    const deltaX = (e.clientX - dragStart.x) * scaleX;
    const deltaY = (e.clientY - dragStart.y) * scaleY;

    setCropRect((prev) => {
      let newRect = { ...prev };

      if (dragging === 'move') {
        newRect.x = Math.max(0, Math.min(imageWidth - prev.width, prev.x + deltaX));
        newRect.y = Math.max(0, Math.min(imageHeight - prev.height, prev.y + deltaY));
      } else if (dragging === 'nw') {
        const newX = Math.max(0, Math.min(prev.x + prev.width - 50, prev.x + deltaX));
        const newY = Math.max(0, Math.min(prev.y + prev.height - 50, prev.y + deltaY));
        newRect.width = prev.width + (prev.x - newX);
        newRect.height = prev.height + (prev.y - newY);
        newRect.x = newX;
        newRect.y = newY;
      } else if (dragging === 'ne') {
        const newY = Math.max(0, Math.min(prev.y + prev.height - 50, prev.y + deltaY));
        newRect.width = Math.max(50, Math.min(imageWidth - prev.x, prev.width + deltaX));
        newRect.height = prev.height + (prev.y - newY);
        newRect.y = newY;
      } else if (dragging === 'sw') {
        const newX = Math.max(0, Math.min(prev.x + prev.width - 50, prev.x + deltaX));
        newRect.width = prev.width + (prev.x - newX);
        newRect.height = Math.max(50, Math.min(imageHeight - prev.y, prev.height + deltaY));
        newRect.x = newX;
      } else if (dragging === 'se') {
        newRect.width = Math.max(50, Math.min(imageWidth - prev.x, prev.width + deltaX));
        newRect.height = Math.max(50, Math.min(imageHeight - prev.y, prev.height + deltaY));
      }

      return newRect;
    });

    setDragStart({ x: e.clientX, y: e.clientY });
  };

  const handleMouseUp = () => {
    setDragging(null);
  };

  useEffect(() => {
    if (dragging) {
      window.addEventListener('mousemove', handleMouseMove);
      window.addEventListener('mouseup', handleMouseUp);
      return () => {
        window.removeEventListener('mousemove', handleMouseMove);
        window.removeEventListener('mouseup', handleMouseUp);
      };
    }
  }, [dragging, dragStart]);

  const handleConfirm = () => {
    onConfirm(
      Math.round(cropRect.x),
      Math.round(cropRect.y),
      Math.round(cropRect.width),
      Math.round(cropRect.height)
    );
  };

  const handleKeyDown = (e: KeyboardEvent) => {
    if (e.key === 'Enter') {
      handleConfirm();
    } else if (e.key === 'Escape') {
      onCancel();
    }
  };

  useEffect(() => {
    window.addEventListener('keydown', handleKeyDown);
    return () => window.removeEventListener('keydown', handleKeyDown);
  }, [cropRect]);

  return (
    <div className="absolute inset-0" style={{ zIndex: VIEWER_Z_INDEX.CROP_SELECTION }}>
      {/* Crop rectangle container - no backdrop, photo remains visible */}
      <div ref={overlayRef} className="absolute inset-0">
        <div
          className="absolute border-2 border-white shadow-lg cursor-move"
          style={{
            left: `${(cropRect.x / imageWidth) * 100}%`,
            top: `${(cropRect.y / imageHeight) * 100}%`,
            width: `${(cropRect.width / imageWidth) * 100}%`,
            height: `${(cropRect.height / imageHeight) * 100}%`,
          }}
          onMouseDown={(e) => handleMouseDown(e, 'move')}
        >
          {/* Corner handles */}
          <div
            className="absolute -top-2 -left-2 w-4 h-4 bg-white border-2 border-blue-500 cursor-nw-resize"
            onMouseDown={(e) => handleMouseDown(e, 'nw')}
          />
          <div
            className="absolute -top-2 -right-2 w-4 h-4 bg-white border-2 border-blue-500 cursor-ne-resize"
            onMouseDown={(e) => handleMouseDown(e, 'ne')}
          />
          <div
            className="absolute -bottom-2 -left-2 w-4 h-4 bg-white border-2 border-blue-500 cursor-sw-resize"
            onMouseDown={(e) => handleMouseDown(e, 'sw')}
          />
          <div
            className="absolute -bottom-2 -right-2 w-4 h-4 bg-white border-2 border-blue-500 cursor-se-resize"
            onMouseDown={(e) => handleMouseDown(e, 'se')}
          />

          {/* Dimension display */}
          <div className="absolute -top-8 left-1/2 -translate-x-1/2 bg-black/60 backdrop-blur-md text-white px-3 py-1 rounded-lg text-sm whitespace-nowrap">
            {Math.round(cropRect.width)} × {Math.round(cropRect.height)}
          </div>
        </div>
      </div>

      {/* Action buttons */}
      <div 
        className="absolute bottom-8 left-1/2 -translate-x-1/2 flex gap-4"
        style={{ zIndex: VIEWER_Z_INDEX.CROP_CONTROLS }}
      >
        <button
          onClick={onCancel}
          className="flex items-center gap-2 bg-black/40 backdrop-blur-xl hover:bg-black/60 text-white px-6 py-3 rounded-xl transition-colors border border-white/10"
        >
          <X className="w-5 h-5" />
          Cancel (ESC)
        </button>
        <button
          onClick={handleConfirm}
          className="flex items-center gap-2 bg-white/90 hover:bg-white text-black px-6 py-3 rounded-xl transition-colors font-medium"
        >
          <Check className="w-5 h-5" />
          Crop (Enter)
        </button>
      </div>
    </div>
  );
};
