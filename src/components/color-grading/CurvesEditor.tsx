import React, { useRef, useEffect, useState } from 'react';
import { CurveAdjustments, CurvePoint } from '../../types/colorGrading';

interface CurvesEditorProps {
  curves: CurveAdjustments;
  onChange: (curves: CurveAdjustments) => void;
}

type CurveChannel = 'rgb' | 'red' | 'green' | 'blue';

const CHANNELS = [
  { key: 'rgb' as CurveChannel, label: 'RGB', color: '#ffffff' },
  { key: 'red' as CurveChannel, label: 'Red', color: '#ef4444' },
  { key: 'green' as CurveChannel, label: 'Green', color: '#22c55e' },
  { key: 'blue' as CurveChannel, label: 'Blue', color: '#3b82f6' },
];

const CANVAS_SIZE = 300;
const POINT_RADIUS = 6;
const GRID_LINES = 4;

export const CurvesEditor: React.FC<CurvesEditorProps> = ({ curves, onChange }) => {
  const canvasRef = useRef<HTMLCanvasElement>(null);
  const [selectedChannel, setSelectedChannel] = useState<CurveChannel>('rgb');
  const [draggedPointIndex, setDraggedPointIndex] = useState<number | null>(null);
  const [hoveredPointIndex, setHoveredPointIndex] = useState<number | null>(null);

  const currentCurve = curves[selectedChannel];

  // Draw the curve editor
  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;

    const ctx = canvas.getContext('2d');
    if (!ctx) return;

    // Clear canvas
    ctx.fillStyle = '#1a1a1a';
    ctx.fillRect(0, 0, CANVAS_SIZE, CANVAS_SIZE);

    // Draw grid
    ctx.strokeStyle = '#333333';
    ctx.lineWidth = 1;
    for (let i = 1; i <= GRID_LINES; i++) {
      const pos = (i / (GRID_LINES + 1)) * CANVAS_SIZE;
      // Vertical lines
      ctx.beginPath();
      ctx.moveTo(pos, 0);
      ctx.lineTo(pos, CANVAS_SIZE);
      ctx.stroke();
      // Horizontal lines
      ctx.beginPath();
      ctx.moveTo(0, pos);
      ctx.lineTo(CANVAS_SIZE, pos);
      ctx.stroke();
    }

    // Draw diagonal reference line
    ctx.strokeStyle = '#444444';
    ctx.lineWidth = 1;
    ctx.setLineDash([5, 5]);
    ctx.beginPath();
    ctx.moveTo(0, CANVAS_SIZE);
    ctx.lineTo(CANVAS_SIZE, 0);
    ctx.stroke();
    ctx.setLineDash([]);

    // Draw curve
    const channelColor = CHANNELS.find((c) => c.key === selectedChannel)?.color || '#ffffff';
    ctx.strokeStyle = channelColor;
    ctx.lineWidth = 2;
    ctx.beginPath();

    // Sort points by x
    const sortedPoints = [...currentCurve].sort((a, b) => a.x - b.x);

    sortedPoints.forEach((point, index) => {
      const x = point.x * CANVAS_SIZE;
      const y = (1 - point.y) * CANVAS_SIZE; // Flip Y axis

      if (index === 0) {
        ctx.moveTo(x, y);
      } else {
        ctx.lineTo(x, y);
      }
    });
    ctx.stroke();

    // Draw control points
    sortedPoints.forEach((point, index) => {
      const x = point.x * CANVAS_SIZE;
      const y = (1 - point.y) * CANVAS_SIZE;

      const isHovered = hoveredPointIndex === index;
      const isDragged = draggedPointIndex === index;

      // Point shadow
      ctx.fillStyle = 'rgba(0, 0, 0, 0.3)';
      ctx.beginPath();
      ctx.arc(x + 1, y + 1, POINT_RADIUS, 0, Math.PI * 2);
      ctx.fill();

      // Point fill
      ctx.fillStyle = isDragged || isHovered ? channelColor : '#ffffff';
      ctx.beginPath();
      ctx.arc(x, y, POINT_RADIUS, 0, Math.PI * 2);
      ctx.fill();

      // Point border
      ctx.strokeStyle = channelColor;
      ctx.lineWidth = 2;
      ctx.beginPath();
      ctx.arc(x, y, POINT_RADIUS, 0, Math.PI * 2);
      ctx.stroke();
    });
  }, [currentCurve, selectedChannel, hoveredPointIndex, draggedPointIndex]);

  const getPointAtPosition = (x: number, y: number): number | null => {
    const sortedPoints = [...currentCurve].sort((a, b) => a.x - b.x);
    
    for (let i = 0; i < sortedPoints.length; i++) {
      const point = sortedPoints[i];
      const px = point.x * CANVAS_SIZE;
      const py = (1 - point.y) * CANVAS_SIZE;
      const distance = Math.sqrt((x - px) ** 2 + (y - py) ** 2);
      
      if (distance <= POINT_RADIUS + 5) {
        return i;
      }
    }
    return null;
  };

  const handleMouseDown = (e: React.MouseEvent<HTMLCanvasElement>) => {
    const canvas = canvasRef.current;
    if (!canvas) return;

    const rect = canvas.getBoundingClientRect();
    const x = e.clientX - rect.left;
    const y = e.clientY - rect.top;

    const pointIndex = getPointAtPosition(x, y);
    
    if (pointIndex !== null) {
      setDraggedPointIndex(pointIndex);
    } else {
      // Add new point
      const newX = x / CANVAS_SIZE;
      const newY = 1 - y / CANVAS_SIZE;
      
      const newPoints = [...currentCurve, { x: newX, y: newY }];
      onChange({
        ...curves,
        [selectedChannel]: newPoints,
      });
    }
  };

  const handleMouseMove = (e: React.MouseEvent<HTMLCanvasElement>) => {
    const canvas = canvasRef.current;
    if (!canvas) return;

    const rect = canvas.getBoundingClientRect();
    const x = e.clientX - rect.left;
    const y = e.clientY - rect.top;

    if (draggedPointIndex !== null) {
      const newX = Math.max(0, Math.min(1, x / CANVAS_SIZE));
      const newY = Math.max(0, Math.min(1, 1 - y / CANVAS_SIZE));

      const sortedPoints = [...currentCurve].sort((a, b) => a.x - b.x);
      const newPoints = [...sortedPoints];
      
      // Don't allow moving first or last point horizontally
      if (draggedPointIndex === 0) {
        newPoints[draggedPointIndex] = { x: 0, y: newY };
      } else if (draggedPointIndex === sortedPoints.length - 1) {
        newPoints[draggedPointIndex] = { x: 1, y: newY };
      } else {
        newPoints[draggedPointIndex] = { x: newX, y: newY };
      }

      onChange({
        ...curves,
        [selectedChannel]: newPoints,
      });
    } else {
      // Update hovered point
      const pointIndex = getPointAtPosition(x, y);
      setHoveredPointIndex(pointIndex);
    }
  };

  const handleMouseUp = () => {
    setDraggedPointIndex(null);
  };

  const handleMouseLeave = () => {
    setDraggedPointIndex(null);
    setHoveredPointIndex(null);
  };

  const handleDoubleClick = (e: React.MouseEvent<HTMLCanvasElement>) => {
    const canvas = canvasRef.current;
    if (!canvas) return;

    const rect = canvas.getBoundingClientRect();
    const x = e.clientX - rect.left;
    const y = e.clientY - rect.top;

    const pointIndex = getPointAtPosition(x, y);
    
    if (pointIndex !== null && pointIndex !== 0 && pointIndex !== currentCurve.length - 1) {
      // Remove point (except first and last)
      const sortedPoints = [...currentCurve].sort((a, b) => a.x - b.x);
      const newPoints = sortedPoints.filter((_, i) => i !== pointIndex);
      onChange({
        ...curves,
        [selectedChannel]: newPoints,
      });
    }
  };

  const handleReset = () => {
    const linear: CurvePoint[] = [
      { x: 0, y: 0 },
      { x: 1, y: 1 },
    ];
    onChange({
      ...curves,
      [selectedChannel]: linear,
    });
  };

  const handleResetAll = () => {
    const linear: CurvePoint[] = [
      { x: 0, y: 0 },
      { x: 1, y: 1 },
    ];
    onChange({
      rgb: [...linear],
      red: [...linear],
      green: [...linear],
      blue: [...linear],
    });
  };

  return (
    <div className="flex flex-col h-full">
      {/* Channel Selector */}
      <div className="flex items-center gap-2 mb-4">
        {CHANNELS.map(({ key, label, color }) => (
          <button
            key={key}
            onClick={() => setSelectedChannel(key)}
            className={`px-3 py-1.5 rounded-lg text-sm font-medium transition-all ${
              selectedChannel === key
                ? 'bg-white/20 text-white ring-2 ring-white/30'
                : 'bg-white/5 text-white/70 hover:bg-white/10'
            }`}
            style={{
              borderLeft: `3px solid ${color}`,
            }}
          >
            {label}
          </button>
        ))}
      </div>

      {/* Canvas */}
      <div className="flex-1 flex items-center justify-center">
        <canvas
          ref={canvasRef}
          width={CANVAS_SIZE}
          height={CANVAS_SIZE}
          onMouseDown={handleMouseDown}
          onMouseMove={handleMouseMove}
          onMouseUp={handleMouseUp}
          onMouseLeave={handleMouseLeave}
          onDoubleClick={handleDoubleClick}
          className="border border-white/10 rounded-lg cursor-crosshair"
        />
      </div>

      {/* Instructions */}
      <div className="mt-4 text-xs text-white/60 space-y-1">
        <p>• Click to add control points</p>
        <p>• Drag points to adjust curve</p>
        <p>• Double-click to remove points</p>
      </div>

      {/* Reset Buttons */}
      <div className="flex gap-2 mt-4 pt-4 border-t border-white/10">
        <button
          onClick={handleReset}
          className="flex-1 px-4 py-2 bg-white/5 hover:bg-white/10 text-white/90 rounded-lg text-sm font-medium transition-colors"
        >
          Reset {CHANNELS.find((c) => c.key === selectedChannel)?.label}
        </button>
        <button
          onClick={handleResetAll}
          className="flex-1 px-4 py-2 bg-white/5 hover:bg-white/10 text-white/90 rounded-lg text-sm font-medium transition-colors"
        >
          Reset All
        </button>
      </div>
    </div>
  );
};
