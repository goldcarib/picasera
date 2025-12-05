import React, { useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { ColorGradingParams, createDefaultColorGrading } from '../../types/colorGrading';
import { HSLControls } from './HSLControls';
import { CurvesEditor } from './CurvesEditor';
import { SplitToning } from './SplitToning';
import { ColorWheels } from './ColorWheels';
import { LUTBrowser } from './LUTBrowser';
import { BeforeAfterComparison } from './BeforeAfterComparison';
import { PresetBrowser } from './PresetBrowser';
import { VIEWER_Z_INDEX } from '../viewer/zIndexConstants';

interface ColorGradingPanelProps {
  photoPath: string;
  onClose: () => void;
  onApply: (newPhotoPath: string) => void;
}

type Tab = 'hsl' | 'curves' | 'split' | 'wheels' | 'lut' | 'presets';

const TABS = [
  { id: 'hsl' as Tab, label: 'HSL', icon: '🎨' },
  { id: 'curves' as Tab, label: 'Curves', icon: '📈' },
  { id: 'split' as Tab, label: 'Split Toning', icon: '🌓' },
  { id: 'wheels' as Tab, label: 'Color Wheels', icon: '🎡' },
  { id: 'lut' as Tab, label: 'LUTs', icon: '🎬' },
  { id: 'presets' as Tab, label: 'Presets', icon: '⭐' },
];

export const ColorGradingPanel: React.FC<ColorGradingPanelProps> = ({
  photoPath,
  onClose,
  onApply,
}) => {
  const [activeTab, setActiveTab] = useState<Tab>('hsl');
  const [params, setParams] = useState<ColorGradingParams>(createDefaultColorGrading());
  const [isApplying, setIsApplying] = useState(false);
  const [showComparison, setShowComparison] = useState(false);
  const [comparisonMode, setComparisonMode] = useState<'toggle' | 'split' | 'side-by-side'>('toggle');
  const [processedImagePath, setProcessedImagePath] = useState<string | null>(null);
  const [history, setHistory] = useState<ColorGradingParams[]>([createDefaultColorGrading()]);
  const [historyIndex, setHistoryIndex] = useState(0);

  const handleApply = async () => {
    setIsApplying(true);
    try {
      const newPath = await invoke<string>('apply_color_grading_command', {
        photoPath,
        params,
      });
      setProcessedImagePath(newPath);
      setShowComparison(true);
      // Don't close immediately - let user review
      // onApply(newPath);
    } catch (error) {
      console.error('Failed to apply color grading:', error);
      alert(`Failed to apply color grading: ${error}`);
    } finally {
      setIsApplying(false);
    }
  };

  const handleSave = () => {
    if (processedImagePath) {
      onApply(processedImagePath);
    }
  };

  const handleReset = () => {
    const defaultParams = createDefaultColorGrading();
    setParams(defaultParams);
    addToHistory(defaultParams);
  };

  const addToHistory = (newParams: ColorGradingParams) => {
    // Remove any history after current index
    const newHistory = history.slice(0, historyIndex + 1);
    newHistory.push(newParams);
    // Keep only last 20 states
    if (newHistory.length > 20) {
      newHistory.shift();
    } else {
      setHistoryIndex(historyIndex + 1);
    }
    setHistory(newHistory);
  };

  const handleUndo = () => {
    if (historyIndex > 0) {
      const newIndex = historyIndex - 1;
      setHistoryIndex(newIndex);
      setParams(history[newIndex]);
    }
  };

  const handleRedo = () => {
    if (historyIndex < history.length - 1) {
      const newIndex = historyIndex + 1;
      setHistoryIndex(newIndex);
      setParams(history[newIndex]);
    }
  };

  return (
    <>
      {/* Comparison overlay - only shown when we have a processed image */}
      {showComparison && processedImagePath && (
        <div className="absolute inset-0 flex items-center justify-center p-8" style={{ zIndex: VIEWER_Z_INDEX.EDIT_PANEL - 1 }}>
          <BeforeAfterComparison
            beforeImage={`asset://localhost/${encodeURIComponent(photoPath)}`}
            afterImage={`asset://localhost/${encodeURIComponent(processedImagePath)}`}
            mode={comparisonMode}
            onModeChange={setComparisonMode}
          />
        </div>
      )}

      {/* Right Side - Control Panel */}
      <div 
        className="absolute right-4 top-20 bottom-20 w-[420px] flex flex-col bg-black/40 backdrop-blur-xl border border-white/10 rounded-xl shadow-2xl"
        style={{ zIndex: VIEWER_Z_INDEX.EDIT_PANEL }}
      >
        {/* Header */}
        <div className="flex items-center justify-between px-6 py-4 border-b border-white/10">
          <div>
            <h2 className="text-xl font-semibold text-white">Color Grading</h2>
            <p className="text-sm text-white/60 mt-1">
              Professional color adjustments
            </p>
          </div>
          <button
            onClick={onClose}
            className="p-2 hover:bg-white/10 rounded-lg transition-colors"
            aria-label="Close"
          >
            <svg
              className="w-6 h-6 text-white/80"
              fill="none"
              stroke="currentColor"
              viewBox="0 0 24 24"
            >
              <path
                strokeLinecap="round"
                strokeLinejoin="round"
                strokeWidth={2}
                d="M6 18L18 6M6 6l12 12"
              />
            </svg>
          </button>
        </div>

        {/* Comparison Toggle */}
        {processedImagePath && (
          <div className="px-6 py-3 border-b border-white/10 bg-white/5">
            <button
              onClick={() => setShowComparison(!showComparison)}
              className="w-full px-4 py-2 bg-white/10 hover:bg-white/20 text-white rounded-lg text-sm font-medium transition-colors"
            >
              {showComparison ? 'Hide' : 'Show'} Before/After
            </button>
          </div>
        )}

        {/* Tabs */}
        <div className="flex border-b border-white/10 overflow-x-auto">
          {TABS.map((tab) => (
            <button
              key={tab.id}
              onClick={() => setActiveTab(tab.id)}
              className={`flex-1 px-3 py-3 text-xs font-medium transition-colors whitespace-nowrap ${
                activeTab === tab.id
                  ? 'bg-white/10 text-white border-b-2 border-white'
                  : 'text-white/60 hover:text-white/80 hover:bg-white/5'
              }`}
            >
              <span className="mr-1.5">{tab.icon}</span>
              {tab.label}
            </button>
          ))}
        </div>

        {/* Tab Content - Scrollable */}
        <div className="flex-1 overflow-y-auto">
          <div className="p-6">
            {activeTab === 'hsl' && (
              <HSLControls
                adjustments={params.hsl}
                onChange={(hsl) => setParams({ ...params, hsl })}
              />
            )}
            {activeTab === 'curves' && (
              <CurvesEditor
                curves={params.curves}
                onChange={(curves) => setParams({ ...params, curves })}
              />
            )}
            {activeTab === 'split' && (
              <SplitToning
                params={params.split_toning}
                onChange={(split_toning) => setParams({ ...params, split_toning })}
              />
            )}
            {activeTab === 'wheels' && (
              <ColorWheels
                params={params.color_wheels}
                onChange={(color_wheels) => setParams({ ...params, color_wheels })}
              />
            )}
            {activeTab === 'lut' && (
              <LUTBrowser
                lutPath={params.lut_path}
                lutIntensity={params.lut_intensity}
                onLutPathChange={(lut_path) => setParams({ ...params, lut_path })}
                onIntensityChange={(lut_intensity) => setParams({ ...params, lut_intensity })}
              />
            )}
            {activeTab === 'presets' && (
              <PresetBrowser
                onLoadPreset={(loadedParams) => setParams(loadedParams)}
                currentParams={params}
              />
            )}
          </div>
        </div>

        {/* Footer */}
        <div className="flex items-center justify-between px-6 py-4 border-t border-white/10 bg-gray-800/50">
          <div className="flex gap-2">
            <button
              onClick={handleUndo}
              disabled={historyIndex === 0}
              className="px-3 py-2 bg-white/5 hover:bg-white/10 text-white/90 rounded-lg text-sm font-medium transition-colors disabled:opacity-30 disabled:cursor-not-allowed"
              title="Undo (Ctrl+Z)"
            >
              ↶ Undo
            </button>
            <button
              onClick={handleRedo}
              disabled={historyIndex === history.length - 1}
              className="px-3 py-2 bg-white/5 hover:bg-white/10 text-white/90 rounded-lg text-sm font-medium transition-colors disabled:opacity-30 disabled:cursor-not-allowed"
              title="Redo (Ctrl+Y)"
            >
              ↷ Redo
            </button>
            <button
              onClick={handleReset}
              className="px-3 py-2 bg-white/5 hover:bg-white/10 text-white/90 rounded-lg text-sm font-medium transition-colors"
            >
              Reset All
            </button>
          </div>

          <div className="flex gap-3">
            <button
              onClick={onClose}
              className="px-6 py-2 bg-white/5 hover:bg-white/10 text-white/90 rounded-lg text-sm font-medium transition-colors"
            >
              Cancel
            </button>
            {!processedImagePath ? (
              <button
                onClick={handleApply}
                disabled={isApplying}
                className="px-6 py-2 bg-white hover:bg-white/90 text-black rounded-lg text-sm font-semibold transition-colors disabled:opacity-50 disabled:cursor-not-allowed"
              >
                {isApplying ? 'Processing...' : 'Preview Changes'}
              </button>
            ) : (
              <button
                onClick={handleSave}
                className="px-6 py-2 bg-white hover:bg-white/90 text-black rounded-lg text-sm font-semibold transition-colors"
              >
                Save & Close
              </button>
            )}
          </div>
        </div>
      </div>
    </>
  );
};
