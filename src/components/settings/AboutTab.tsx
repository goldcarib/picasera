import React from 'react';

export const AboutTab: React.FC = () => {
  return (
    <div className="space-y-6">
      <section>
        <h3 className="text-lg font-semibold text-white mb-4">About Picasero</h3>
        <div className="bg-gray-800 rounded-lg p-4 space-y-2">
          <div className="flex justify-between">
            <span className="text-gray-400">Version</span>
            <span className="text-white">1.0.0</span>
          </div>
          <div className="flex justify-between">
            <span className="text-gray-400">Platform</span>
            <span className="text-white">Tauri + React</span>
          </div>
          <div className="flex justify-between">
            <span className="text-gray-400">Database</span>
            <span className="text-white">SQLite</span>
          </div>
        </div>
      </section>
    </div>
  );
};
