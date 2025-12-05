# Design Document

## Overview

Face detection and tagging uses computer vision to automatically detect faces in photos, allows manual tagging with names, suggests similar faces for batch tagging, and enables filtering photos by person. The system uses a Rust-based face detection library for performance and runs detection as a background task.

## Architecture

```
┌─────────────────────────────────────────────────────────┐
│                    Frontend (React)                      │
│  ┌──────────────────┐  ┌──────────────────────────────┐│
│  │  FaceTagging     │  │  PersonFilter                ││
│  │  Component       │  │  Component                   ││
│  └──────────────────┘  └──────────────────────────────┘│
│  ┌──────────────────┐  ┌──────────────────────────────┐│
│  │  PersonProfile   │  │  FaceSuggestions             ││
│  │  Component       │  │  Component                   ││
│  └──────────────────┘  └──────────────────────────────┘│
└─────────────────────────────────────────────────────────┘
                          │
                    Tauri Invoke
                          │
┌─────────────────────────────────────────────────────────┐
│                  Rust Backend                            │
│  ┌──────────────────┐  ┌──────────────────────────────┐│
│  │  Face Detector   │  │  Face Clustering             ││
│  │  (rustface)      │  │  (similarity)                ││
│  └──────────────────┘  └──────────────────────────────┘│
│  ┌──────────────────┐  ┌──────────────────────────────┐│
│  │  Face Database   │  │  Background Worker           ││
│  │  (faces.json)    │  │  (async detection)           ││
│  └──────────────────┘  └──────────────────────────────┘│
└─────────────────────────────────────────────────────────┘
```

## Components and Interfaces

### Backend: Face Detection

Use `rustface` crate for face detection:
```rust
pub struct FaceDetection {
    pub photo_path: String,
    pub faces: Vec<Face>,
}

pub struct Face {
    pub id: String,
    pub bbox: BoundingBox,  // x, y, width, height
    pub confidence: f32,
    pub embedding: Vec<f32>,  // Face embedding for similarity
    pub person_id: Option<String>,
}

#[tauri::command]
async fn detect_faces(photo_path: String) -> Result<FaceDetection, String>

#[tauri::command]
async fn start_face_detection_batch() -> Result<(), String>

#[tauri::command]
fn tag_face(face_id: String, person_name: String) -> Result<(), String>

#[tauri::command]
fn get_similar_faces(face_id: String, threshold: f32) -> Result<Vec<Face>, String>
```

### Backend: Face Clustering

Use cosine similarity on face embeddings:
```rust
fn calculate_similarity(embedding1: &[f32], embedding2: &[f32]) -> f32 {
    // Cosine similarity calculation
}

fn find_similar_faces(target_face: &Face, all_faces: &[Face], threshold: f32) -> Vec<Face> {
    // Return faces with similarity > threshold
}
```

### Frontend: Face Tagging UI

Overlay on fullscreen viewer:
- Click detected face to tag
- Show bounding box on hover
- Input field for person name
- Autocomplete from existing people
- Batch tagging suggestions

### Frontend: Person Filter

Similar to other filters:
- Dropdown with all tagged people
- Photo count per person
- Multi-select support
- Clear filter button

## Data Models

### Face Database Structure

```json
{
    "faces": [
        {
            "id": "face-uuid-1",
            "photo_path": "/path/to/photo.jpg",
            "bbox": { "x": 100, "y": 150, "width": 200, "height": 200 },
            "confidence": 0.95,
            "embedding": [0.1, 0.2, ...],
            "person_id": "person-uuid-1"
        }
    ],
    "people": [
        {
            "id": "person-uuid-1",
            "name": "John Doe",
            "face_count": 42,
            "created_at": 1234567890
        }
    ]
}
```

## Correctness Properties

### Property 1: Face detection persistence
*For any* photo with detected faces, the face data should persist across app restarts.
**Validates: Requirements 1.2, 2.3**

### Property 2: Tag uniqueness
*For any* face, it should have at most one person tag at any time.
**Validates: Requirements 2.2, 2.4**

### Property 3: Filter accuracy
*For any* person filter, all returned photos should contain at least one face tagged with that person.
**Validates: Requirements 4.1, 4.5**

### Property 4: Similarity threshold
*For any* face similarity search with threshold T, all returned faces should have similarity >= T.
**Validates: Requirements 3.1, 3.5**

## Error Handling

- Face detection failure: Log error, continue with other photos
- No faces detected: Store empty face array
- Tagging errors: Show user-friendly message
- Background task interruption: Resume from last processed photo

## Testing Strategy

### Unit Tests
- Test face detection with various photos
- Test similarity calculation
- Test tagging logic
- Test filter accuracy

### Integration Tests
- Test full detection → tagging → filtering flow
- Test batch detection performance
- Test face clustering accuracy
- Test background task resumption

## Implementation Details

### Face Detection Library

Use `rustface` crate:
```toml
[dependencies]
rustface = "0.1"
```

### Face Embedding

Use pre-trained model for face embeddings:
- Extract 128-dimensional face embedding
- Use for similarity comparison
- Store with face data

### Background Detection

Run face detection as background task:
- Process photos in batches
- Emit progress events
- Pausable/resumable
- Low priority to avoid blocking UI

### Performance Optimizations

1. Detect faces during initial indexing
2. Cache face embeddings
3. Batch process for efficiency
4. Use worker threads for detection
5. Limit concurrent detections

## Future Enhancements

1. Automatic face recognition (match to existing people)
2. Face quality scoring
3. Age/gender estimation
4. Facial expression detection
5. Face-based smart albums
