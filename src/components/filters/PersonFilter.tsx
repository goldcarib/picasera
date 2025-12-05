import React, { useState, useMemo, useEffect } from 'react';
import { Users, X, User } from 'lucide-react';
import { Person } from '../../types';
import { useTauri } from '../../hooks';

interface PersonFilterProps {
  selectedPeople: string[];
  onPeopleSelect: (personIds: string[]) => void;
}

export const PersonFilter: React.FC<PersonFilterProps> = ({
  selectedPeople,
  onPeopleSelect,
}) => {
  const [showDropdown, setShowDropdown] = useState(false);
  const [searchTerm, setSearchTerm] = useState('');
  const [people, setPeople] = useState<Person[]>([]);
  const [loading, setLoading] = useState(false);
  
  const { getAllPeople } = useTauri();

  // Load people when dropdown opens
  useEffect(() => {
    if (showDropdown && people.length === 0) {
      loadPeople();
    }
  }, [showDropdown]);

  const loadPeople = async () => {
    try {
      setLoading(true);
      const allPeople = await getAllPeople() as Person[];
      // Sort by face count (descending), then by name
      const sorted = allPeople.sort((a, b) => 
        b.face_count - a.face_count || a.name.localeCompare(b.name)
      );
      setPeople(sorted);
    } catch (error) {
      console.error('Failed to load people:', error);
      setPeople([]);
    } finally {
      setLoading(false);
    }
  };

  // Filter people by search term
  const filteredPeople = useMemo(() => {
    if (!searchTerm) return people;
    const term = searchTerm.toLowerCase();
    return people.filter(person => 
      person.name.toLowerCase().includes(term)
    );
  }, [people, searchTerm]);

  const handleTogglePerson = (personId: string) => {
    if (selectedPeople.includes(personId)) {
      // Remove from selection
      onPeopleSelect(selectedPeople.filter(id => id !== personId));
    } else {
      // Add to selection
      onPeopleSelect([...selectedPeople, personId]);
    }
  };

  const handleClear = () => {
    onPeopleSelect([]);
    setShowDropdown(false);
    setSearchTerm('');
  };

  const getSelectedNames = () => {
    return selectedPeople
      .map(id => people.find(p => p.id === id)?.name)
      .filter(Boolean)
      .join(', ');
  };

  return (
    <div className="relative">
      <button
        onClick={() => setShowDropdown(!showDropdown)}
        className="p-2 hover:bg-gray-700 rounded-lg transition-colors text-gray-400 hover:text-white relative"
        title={selectedPeople.length > 0 ? `People: ${getSelectedNames()}` : "Filter by person"}
        aria-label="Filter by person"
      >
        <Users className="w-5 h-5" />
        {selectedPeople.length > 0 && (
          <div
            className="absolute -top-0.5 -right-0.5 w-3 h-3 rounded-full bg-white border-2 border-gray-800"
          />
        )}
      </button>

      {showDropdown && (
        <div className="absolute top-full left-0 mt-2 bg-gray-800/95 backdrop-blur-sm border border-gray-700 rounded-lg shadow-xl z-50 min-w-[280px] max-w-[320px]">
          <div className="p-4">
            <div className="flex items-center justify-between mb-3">
              <h3 className="text-sm font-semibold text-white">Filter by Person</h3>
              <button
                onClick={() => setShowDropdown(false)}
                className="text-gray-400 hover:text-white transition-colors"
              >
                <X className="w-4 h-4" />
              </button>
            </div>

            {/* Search input */}
            <input
              type="text"
              value={searchTerm}
              onChange={(e) => setSearchTerm(e.target.value)}
              placeholder="Search people..."
              className="w-full px-3 py-2 bg-gray-700 border border-gray-600 rounded-lg text-white text-sm placeholder-gray-400 focus:outline-none focus:border-white/30 mb-3"
            />

            {/* People list */}
            <div className="max-h-64 overflow-y-auto space-y-1">
              {loading ? (
                <div className="text-center py-4 text-gray-400 text-sm">
                  Loading people...
                </div>
              ) : filteredPeople.length > 0 ? (
                filteredPeople.map((person) => {
                  const isSelected = selectedPeople.includes(person.id);
                  return (
                    <button
                      key={person.id}
                      onClick={() => handleTogglePerson(person.id)}
                      className={`w-full flex items-center justify-between px-3 py-2 rounded-lg text-sm transition-colors ${
                        isSelected
                          ? 'bg-white/10 text-white'
                          : 'text-gray-300 hover:bg-gray-700'
                      }`}
                    >
                      <span className="flex items-center gap-2">
                        <User className="w-3 h-3" />
                        {person.name}
                      </span>
                      <span className="text-gray-400 text-xs">
                        {person.face_count} {person.face_count === 1 ? 'photo' : 'photos'}
                      </span>
                    </button>
                  );
                })
              ) : (
                <div className="text-center py-4 text-gray-400 text-sm">
                  {searchTerm ? 'No people found' : 'No tagged people yet'}
                </div>
              )}
            </div>

            {/* Selection summary */}
            {selectedPeople.length > 0 && (
              <div className="mt-3 px-3 py-2 bg-gray-700/50 rounded-lg text-xs text-gray-300">
                {selectedPeople.length} {selectedPeople.length === 1 ? 'person' : 'people'} selected
              </div>
            )}

            {/* Clear button */}
            {selectedPeople.length > 0 && (
              <button
                onClick={handleClear}
                className="w-full mt-3 flex items-center justify-center gap-2 px-3 py-2 bg-gray-700 hover:bg-gray-600 text-white rounded-lg text-sm transition-colors"
              >
                <X className="w-4 h-4" />
                Clear person filter
              </button>
            )}

            {/* Empty state message */}
            {!loading && people.length === 0 && (
              <div className="text-center py-4 text-gray-400 text-sm">
                No tagged people found.
                <br />
                Tag faces in photos to filter by person.
              </div>
            )}
          </div>
        </div>
      )}
    </div>
  );
};
