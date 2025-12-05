import React, { useRef, useEffect, useState } from 'react';
import { ColorWheelParams, ColorWheelAdjustment } from '../../types/colorGrading';

interface ColorWheelsProps {
  params: ColorWheelParams;
  onChange: (params: ColorWheelParams) => void;
}

type WheelType = 'shadows' | 'midtones' | 'highlights';

const WHEEL_SIZE = 150;
const WHEEL_RADIUS = WHEEL_SIZE / 2;
const INDICATOR_RADIUS = 8;

const ColorWheel: React.FC<{
  type: WheelType;
  adjustment: ColorWheelAdjustment;
  onChange: (adjustment: ColorWheelAdjustment) => void;
}> = ({ type, adjustment, onChange }) => {
  const canvasRef = useRef<HTMLCanvasElement>(null);
  const [isDragging, setIsDragging] = useState(false);

  // Draw the color wheel
  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;

    const ctx = canvas.getContext('2d');
    if (!ctx) return;

    // Clear canvas
    ctx.clearRect(0, 0, WHEEL_SIZE, WHEEL_SIZE);

    // Draw color wheel
    const centerX = WHEEL_RADIUS;
    const centerY = WHEEL_RADIUS;

    // Create radial gradient for saturation
    for (let angle = 0; angle < 360; angle += 1) {
      const startAngle = (angle * Math.PI) / 180;
      const endAngle = ((angle + 1) * Math.PI) / 180;

      for (let radius = 0; radius < WHEEL_RADIUS; radius += 1) {
        const saturation = (radius / WHEEL_RADIUS) * 100;
        const hue = angle;

        ctx.fillStyle = `hsl(${hue}, ${saturation}%, 50%)`;
        ctx.beginPath();
        ctx.moveTo(centerX, centerY);
        ctx.arc(centerX, centerY, radius, startAngle, endAngle);
        ctx.closePath();
        ctx.fill();
      }
    }

    // Draw center circle (neutral)
    ctx.fillStyle = '#808080';
    ctx.beginPath();
    ctx.arc(centerX, centerY, 15, 0, Math.PI * 2);
    ctx.fill();

    // Draw border
    ctx.strokeStyle = '#ffffff40';
    ctx.lineWidth = 2;
    ctx.beginPath();
    ctx.arc(centerX, centerY, WHEEL_RADIUS - 1, 0, Math.PI * 2);
    ctx.stroke();

    // Draw indicator
    const indicatorX = centerX + adjustment.x * (WHEEL_RADIUS - 20);
    const indicatorY = centerY + adjustment.y * (WHEEL_RADIUS - 20);

    // Indicator shadow
    ctx.fillStyle = 'rgba(0, 0, 0, 0.5)';
    ctx.beginPath();
    ctx.arc(indicatorX + 1, indicatorY + 1, INDICATOR_RADIUS, 0, Math.PI * 2);
    ctx.fill();

    // Indicator
    ctx.fillStyle = '#ffffff';
    ctx.beginPath();
    ctx.arc(indicatorX, indicatorY, INDICATOR_RADIUS, 0, Math.PI * 2);
    ctx.fill();

    ctx.strokeStyle = '#000000';
    ctx.lineWidth = 2;
    ctx.beginPath();
    ctx.arc(indicatorX, indicatorY, INDICATOR_RADIUS, 0, Math.PI * 2);
    ctx.stroke();
  }, [adjustment]);

  const handleMouseDown = (e: React.MouseEvent<HTMLCanvasElement>) => {
    setIsDragging(true);
    updatePosition(e);
  };

  const handleMouseMove = (e: React.MouseEvent<HTMLCanvasElement>) => {
    if (isDragging) {
      updatePosition(e);
    }
  };

  const handleMouseUp = () => {
    setIsDragging(false);
  };

  const updatePosition = (e: React.MouseEvent<HTMLCanvasElement>) => {
    const canvas = canvasRef.current;
    if (!canvas) return;

    const rect = canvas.getBoundingClientRect();
    const x = e.clientX - rect.left - WHEEL_RADIUS;
    const y = e.clientY - rect.top - WHEEL_RADIUS;

    // Calculate distance from center
    const distance = Math.sqrt(x * x + y * y);
    const maxDistance = WHEEL_RADIUS - 20;

    // Clamp to wheel radius
    let newX = x;
    let newY = y;

    if (distance > maxDistance) {
      const angle = Math.atan2(y, x);
      newX = Math.cos(angle) * maxDistance;
      newY = Math.sin(angle) * maxDistance;
    }

    // Normalize to -1 to 1
    onChange({
      x: newX / maxDistance,
      y: newY / maxDistance,
    });
  };

  const handleReset = () => {
    onChange({ x: 0, y: 0 });
  };

  const getLabel = () => {
    switch (type) {
      case 'shadows':
        return 'Shadows';
      case 'midtones':
        return 'Midtones';
      case 'highlights':
        return 'Highlights';
    }
  };

  const getIcon = () => {
    switch (type) {
      case 'shadows':
        return <div className="w-4 h-4 rounded-full bg-black/80 border border-white/20" />;
      case 'midtones':
        return <div className="w-4 h-4 rounded-full bg-gray-500" />;
      case 'highlights':
        return <div className="w-4 h-4 rounded-full bg-white/80" />;
    }
  };

  return (
    <div className="flex flex-col items-center space-y-3">
      <div className="flex items-center gap-2">
        {getIcon()}
        <h3 className="text-sm font-semibold text-white/90">{getLabel()}</h3>
      </div>

      <canvas
        ref={canvasRef}
        width={WHEEL_SIZE}
        height={WHEEL_SIZE}
        onMouseDown={handleMouseDown}
        onMouseMove={handleMouseMove}
        onMouseUp={handleMouseUp}
        onMouseLeave={handleMouseUp}
        className="cursor-crosshair rounded-full"
      />

      <div className="text-xs text-white/60">
        X: {adjustment.x.toFixed(2)}, Y: {adjustment.y.toFixed(2)}
      </div>

      <button
        onClick={handleReset}
        className="px-3 py-1 bg-white/5 hover:bg-white/10 text-white/80 rounded text-xs font-medium transition-colors"
      >
        Reset
      </button>
    </div>
  );
};

export const ColorWheels: React.FC<ColorWheelsProps> = ({ params, onChange }) => {
  const handleShadowsChange = (adjustment: ColorWheelAdjustment) => {
    onChange({ ...params, shadows: adjustment });
  };

  const handleMidtonesChange = (adjustment: ColorWheelAdjustment) => {
    onChange({ ...params, midtones: adjustment });
  };

  const handleHighlightsChange = (adjustment: ColorWheelAdjustment) => {
    onChange({ ...params, highlights: adjustment });
  };

  const handleResetAll = () => {
    onChange({
      shadows: { x: 0, y: 0 },
      midtones: { x: 0, y: 0 },
      highlights: { x: 0, y: 0 },
    });
  };

  return (
    <div className="flex flex-col h-full">
      <div className="flex-1 grid grid-cols-3 gap-6 items-start justify-items-center">
        <ColorWheel type="shadows" adjustment={params.shadows} onChange={handleShadowsChange} />
        <ColorWheel type="midtones" adjustment={params.midtones} onChange={handleMidtonesChange} />
        <ColorWheel
          type="highlights"
          adjustment={params.highlights}
          onChange={handleHighlightsChange}
        />
      </div>

      <div className="pt-4 border-t border-white/10 mt-6">
        <button
          onClick={handleResetAll}
          className="w-full px-4 py-2 bg-white/5 hover:bg-white/10 text-white/90 rounded-lg text-sm font-medium transition-colors"
        >
          Reset All Wheels
        </button>
      </div>
    </div>
  );
};
