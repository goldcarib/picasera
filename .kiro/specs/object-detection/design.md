# Design Document

## Overview

Object and activity detection uses YOLO (You Only Look Once) computer vision to automatically detect objects in photos, enables filtering by object type, suggests activity tags based on object combinations, and provides manual tagging capabilities. The system uses a Rust-based YOLO implementation for performance and runs detection as a background task.

## Architecture

```
┌─────────────────────────────────────────────────────────┐
│                    Frontend (React)                      │
│  ┌──────────────────┐  ┌──────────────────────────────┐│
│  │  ObjectOverlay   │  │  ObjectFilter                ││
│  │  Component       │  │  Component                   ││
│  └──────────────────┘  └──────────────────────────────┘│
│  ┌──────────────────┐  ┌──────────────────────────────┐│
│  │  ActivityTagger  │  │  ObjectSearch                ││
│  │  Component       │  │  Component                   ││
│  └──────────────────┘  └──────────────────────────────┘│
└─────────────────────────────────────────────────────────┘
                          │
                    Tauri Invoke
                          │
┌─────────────────────────────────────────────────────────┐
│                  Rust Backend                            │
│  ┌──────────────────┐  ┌──────────────────────────────┐│
│  │  YOLO Detector   │  │  Activity Suggester          ││
│  │  (tract/ort)     │  │  (rule-based)                ││
│  └──────────────────┘  └──────────────────────────────┘│
│  ┌──────────────────┐  ┌──────────────────────────────┐│
│  │  Object Database │  │  Background Worker           ││
│  │  (objects.json)  │  │  (async detection)           ││
│  └──────────────────┘  └──────────────────────────────┘│
└─────────────────────────────────────────────────────────┘
```

## Components and Interfaces

### Backend: YOLO Object Detection

Use `tract` or `ort` (ONNX Runtime) for running YOLO models:

```rust
pub struct ObjectDetector {
    model: tract_onnx::prelude::SimplePlan<TypedFact, Box<dyn TypedOp>, Graph<TypedFact, Box<dyn TypedOp>>>,
    class_names: Vec<String>,
    confidence_threshold: f32,
}

pub struct Detection {
    pub id: String,
    pub photo_path: String,
    pub class_name: String,
    pub class_id: u32,
    pub bbox: BoundingBox,
    pub confidence: f32,
    pub is_manual: bool,
}

pub struct BoundingBox {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

#[tauri::command]
async fn detect_objects(photo_path: String) -> Result<Vec<Detection>, String>

#[tauri::command]
async fn start_object_detection_batch() -> Result<(), String>

#[tauri::command]
fn add_manual_tag(photo_path: String, class_name: String, bbox: BoundingBox) -> Result<(), String>

#[tauri::command]
fn remove_object_tag(detection_id: String) -> Result<(), String>

#[tauri::command]
fn filter_photos_by_objects(object_classes: Vec<String>) -> Result<Vec<String>, String>
```

### Backend: Activity Suggestion

Rule-based system for suggesting activities:

```rust
pub struct ActivityRule {
    pub activity_name: String,
    pub required_objects: Vec<String>,
    pub optional_objects: Vec<String>,
    pub min_confidence: f32,
}

pub struct ActivitySuggestion {
    pub activity_name: String,
    pub confidence: f32,
    pub matching_objects: Vec<String>,
}

#[tauri::command]
fn suggest_activities(photo_path: String) -> Result<Vec<ActivitySuggestion>, String>

#[tauri::command]
fn apply_activity_tag(photo_path: String, activity_name: String) -> Result<(), String>

#[tauri::command]
fn reject_activity_suggestion(photo_path: String, activity_name: String) -> Result<(), String>
```

### Frontend: Object Overlay UI

Display detected objects in fullscreen viewer:
- Show bounding boxes on hover
- Display object class and confidence
- Toggle overlay visibility
- Click to add manual tags
- Different styling for low-confidence detections

### Frontend: Object Filter

Similar to other filters:
- Multi-select object classes
- Show photo count per class
- Semantic search (e.g., "animals" matches dog, cat, bird)
- Clear filter button

### Frontend: Activity Tagger

Suggestion-based tagging:
- Show activity suggestions based on detected objects
- Accept/reject suggestions
- Manual activity tagging
- Activity-based filtering

## Data Models

### Object Detection Database Structure

```json
{
    "detections": [
        {
            "id": "detection-uuid-1",
            "photo_path": "/path/to/photo.jpg",
            "class_name": "dog",
            "class_id": 16,
            "bbox": { "x": 100.5, "y": 150.2, "width": 200.0, "height": 180.0 },
            "confidence": 0.92,
            "is_manual": false,
            "created_at": 1234567890
        }
    ],
    "activity_tags": [
        {
            "photo_path": "/path/to/photo.jpg",
            "activity_name": "fishing",
            "confidence": 0.85,
            "is_manual": false,
            "created_at": 1234567890
        }
    ],
    "rejected_suggestions": [
        {
            "photo_path": "/path/to/photo.jpg",
            "activity_name": "swimming",
            "rejected_at": 1234567890
        }
    ]
}
```

### COCO Object Classes

YOLO trained on COCO dataset detects 80 classes:
- **People**: person
- **Vehicles**: bicycle, car, motorcycle, airplane, bus, train, truck, boat
- **Animals**: bird, cat, dog, horse, sheep, cow, elephant, bear, zebra, giraffe
- **Sports**: frisbee, skis, snowboard, sports ball, kite, baseball bat, baseball glove, skateboard, surfboard, tennis racket
- **Kitchen**: bottle, wine glass, cup, fork, knife, spoon, bowl
- **Furniture**: chair, couch, potted plant, bed, dining table, toilet
- **Electronics**: tv, laptop, mouse, remote, keyboard, cell phone
- **Appliances**: microwave, oven, toaster, sink, refrigerator
- **Indoor**: book, clock, vase, scissors, teddy bear, hair drier, toothbrush
- **Outdoor**: traffic light, fire hydrant, stop sign, parking meter, bench
- **Food**: banana, apple, sandwich, orange, broccoli, carrot, hot dog, pizza, donut, cake

### Activity Rules

Example activity detection rules:

```rust
vec![
    ActivityRule {
        activity_name: "fishing".to_string(),
        required_objects: vec!["person".to_string()],
        optional_objects: vec!["boat".to_string(), "surfboard".to_string()],
        min_confidence: 0.7,
    },
    ActivityRule {
        activity_name: "cooking".to_string(),
        required_objects: vec!["person".to_string()],
        optional_objects: vec!["oven".to_string(), "microwave".to_string(), "bowl".to_string(), "knife".to_string()],
        min_confidence: 0.6,
    },
    ActivityRule {
        activity_name: "sports".to_string(),
        required_objects: vec!["person".to_string(), "sports ball".to_string()],
        optional_objects: vec!["frisbee".to_string(), "skateboard".to_string(), "surfboard".to_string()],
        min_confidence: 0.7,
    },
    // ... more rules
]
```

### Semantic Object Groups

For natural language search:

```rust
pub struct ObjectGroup {
    pub group_name: String,
    pub object_classes: Vec<String>,
}

// Examples:
// "animals" -> ["dog", "cat", "bird", "horse", "sheep", "cow", "elephant", "bear", "zebra", "giraffe"]
// "vehicles" -> ["car", "truck", "bus", "motorcycle", "bicycle", "airplane", "boat", "train"]
// "outdoor" -> ["bench", "traffic light", "fire hydrant", "stop sign", "parking meter", "kite"]
// "pets" -> ["dog", "cat", "bird"]
```

## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system-essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

### Property 1: Detection metadata completeness
*For any* detected object, the stored metadata should contain class name, bounding box coordinates, and confidence score.
**Validates: Requirements 1.2**

### Property 2: Multiple detection independence
*For any* photo with multiple detected objects, each object should be stored as a separate, independent detection record.
**Validates: Requirements 1.3**

### Property 3: Re-indexing updates detections
*For any* photo that is re-indexed, the new detections should replace the old detections in storage.
**Validates: Requirements 1.5**

### Property 4: Object filter accuracy
*For any* selected object class, all returned photos should contain at least one detection of that class.
**Validates: Requirements 2.1**

### Property 5: Multi-filter union behavior
*For any* set of selected object filters, the returned photos should be the union of photos containing any of the selected objects.
**Validates: Requirements 2.2**

### Property 6: Filter count accuracy
*For any* active object filter, the displayed count should equal the number of photos in the filtered results.
**Validates: Requirements 2.3**

### Property 7: Clear filter restoration
*For any* filtered state, clearing all filters should return the complete unfiltered photo set.
**Validates: Requirements 2.4**

### Property 8: Multi-object filter inclusion
*For any* photo with multiple detected objects, that photo should appear in filter results for each of its detected object classes.
**Validates: Requirements 2.5**

### Property 9: Overlay presence
*For any* photo viewed in fullscreen with detections, the UI should render overlay elements for each detection.
**Validates: Requirements 3.1**

### Property 10: Hover interaction
*For any* detected object overlay, hovering should trigger highlight and display object class information.
**Validates: Requirements 3.2**

### Property 11: Confidence display
*For any* displayed detection, the confidence score should be visible in the UI.
**Validates: Requirements 3.3**

### Property 12: Overlay toggle round-trip
*For any* photo with object overlays, toggling overlay off then on should restore the original overlay state.
**Validates: Requirements 3.4**

### Property 13: Low-confidence visual distinction
*For any* detection with confidence below the threshold, the UI should apply different visual styling than high-confidence detections.
**Validates: Requirements 3.5**

### Property 14: Manual tag persistence
*For any* manually added object tag, retrieving the photo's detections should include that manual tag.
**Validates: Requirements 4.2**

### Property 15: Selective tag deletion
*For any* photo with multiple object tags, removing one tag should not affect the other tags on that photo.
**Validates: Requirements 4.3**

### Property 16: Tag source distinction
*For any* object tag, the system should be able to determine whether it was automatically detected or manually added.
**Validates: Requirements 4.4**

### Property 17: Tag edit persistence round-trip
*For any* photo with edited tags, restarting the app and loading the photo should preserve all tag edits.
**Validates: Requirements 4.5**

### Property 18: Activity suggestion logic
*For any* photo with object combinations matching an activity rule, the system should suggest that activity.
**Validates: Requirements 5.1**

### Property 19: Activity acceptance persistence
*For any* accepted activity suggestion, the photo should have that activity tag in its metadata.
**Validates: Requirements 5.2**

### Property 20: Rejection prevents re-suggestion
*For any* rejected activity suggestion, similar photos should not receive the same suggestion again.
**Validates: Requirements 5.3**

### Property 21: Activity filter accuracy
*For any* activity filter, all returned photos should have that activity tag.
**Validates: Requirements 5.5**

### Property 22: Progress indicator presence
*For any* ongoing object detection process, the UI should display a progress indicator.
**Validates: Requirements 6.2**

### Property 23: Detection completion UI update
*For any* completed object detection, the UI should reflect the new detections without requiring manual refresh.
**Validates: Requirements 6.4**

### Property 24: Detection resumption round-trip
*For any* interrupted object detection process, restarting the app should resume detection from the last processed photo.
**Validates: Requirements 6.5**

### Property 25: Confidence threshold filtering
*For any* confidence threshold setting, only detections with confidence greater than or equal to that threshold should be displayed.
**Validates: Requirements 7.1**

### Property 26: Detection enable/disable respect
*For any* detection enabled/disabled setting, the system should honor that preference and only detect when enabled.
**Validates: Requirements 7.2**

### Property 27: Class selection filtering
*For any* set of selected object classes to detect, the system should only return detections for those specific classes.
**Validates: Requirements 7.3**

### Property 28: Settings persistence round-trip
*For any* changed detection settings, restarting the app should preserve those settings.
**Validates: Requirements 7.5**

### Property 29: Semantic search matching
*For any* object search query, the results should include both exact class matches and semantically similar classes.
**Validates: Requirements 8.4**

### Property 30: Search result match indication
*For any* search result photo, the UI should indicate which detected objects matched the search query.
**Validates: Requirements 8.5**

## Error Handling

- Object detection failure: Log error, continue with other photos
- No objects detected: Store empty detection array
- Model loading failure: Show user-friendly error, disable detection
- Invalid bounding box: Skip detection, log warning
- Background task interruption: Save progress, resume on restart

## Testing Strategy

### Unit Tests
- Test YOLO model loading and inference
- Test bounding box coordinate calculations
- Test activity rule matching logic
- Test semantic object grouping
- Test filter accuracy with known detections

### Property-Based Tests
- Test detection metadata completeness across random images
- Test multi-filter union behavior with random filter combinations
- Test confidence threshold filtering with random thresholds
- Test tag persistence across random edit operations
- Test activity suggestion logic with random object combinations

### Integration Tests
- Test full detection → tagging → filtering flow
- Test batch detection performance
- Test background task resumption
- Test manual tag editing workflow
- Test semantic search with various queries

## Implementation Details

### YOLO Model Selection

Use YOLOv5 or YOLOv8 with ONNX format:
- **YOLOv5s**: Smallest, fastest (7MB, ~140 FPS)
- **YOLOv5m**: Medium (21MB, ~100 FPS)
- **YOLOv5l**: Large (47MB, ~70 FPS)
- **YOLOv8n**: Nano, newest (6MB, ~150 FPS)

Recommendation: Start with YOLOv5s or YOLOv8n for balance of speed and accuracy.

### ONNX Runtime Integration

```toml
[dependencies]
tract-onnx = "0.21"  # Pure Rust ONNX runtime
# OR
ort = "2.0"  # ONNX Runtime bindings (faster, requires C++ runtime)
```

### Model Download and Storage

```rust
// Model stored in app data directory
// %APPDATA%/picasero/models/yolov5s.onnx (Windows)
// ~/.local/share/picasero/models/yolov5s.onnx (Linux)
// ~/Library/Application Support/picasero/models/yolov5s.onnx (macOS)

pub fn get_model_path() -> Result<PathBuf, String> {
    let app_dir = dirs::data_dir()
        .ok_or_else(|| "Could not determine app data directory".to_string())?;
    
    let model_dir = app_dir.join("picasero").join("models");
    std::fs::create_dir_all(&model_dir)
        .map_err(|e| format!("Failed to create models directory: {}", e))?;
    
    Ok(model_dir.join("yolov5s.onnx"))
}
```

### Image Preprocessing

YOLO requires specific input format:
- Resize to 640x640 (or model-specific size)
- Normalize pixel values to [0, 1]
- Convert to RGB
- Transpose to NCHW format (batch, channels, height, width)

```rust
fn preprocess_image(img: &DynamicImage) -> Result<Tensor, String> {
    let img = img.resize_exact(640, 640, image::imageops::FilterType::Triangle);
    let img = img.to_rgb8();
    
    // Convert to f32 and normalize
    let data: Vec<f32> = img
        .pixels()
        .flat_map(|p| vec![p[0] as f32 / 255.0, p[1] as f32 / 255.0, p[2] as f32 / 255.0])
        .collect();
    
    // Reshape to NCHW format
    // ... tensor reshaping logic
    
    Ok(tensor)
}
```

### Post-processing

YOLO outputs require Non-Maximum Suppression (NMS):
- Filter by confidence threshold
- Apply NMS to remove overlapping boxes
- Convert normalized coordinates to pixel coordinates

```rust
fn postprocess_detections(
    output: &Tensor,
    confidence_threshold: f32,
    iou_threshold: f32,
) -> Vec<Detection> {
    // Parse YOLO output format
    // Apply confidence filtering
    // Apply NMS
    // Convert to Detection structs
}
```

### Background Detection

Run object detection as background task:
- Process photos in batches (e.g., 10 at a time)
- Emit progress events via Tauri
- Pausable/resumable
- Low priority to avoid blocking UI
- Save progress after each batch

### Performance Optimizations

1. Detect objects during initial indexing (piggyback on photo scan)
2. Cache detection results in database
3. Batch process for efficiency
4. Use worker threads for detection
5. Limit concurrent detections (e.g., max 2 at a time)
6. Resize images before detection (max 1920px)
7. Skip detection for very small images (<100px)

### Semantic Search Implementation

```rust
pub fn search_objects(query: &str, detections: &[Detection]) -> Vec<String> {
    let query_lower = query.to_lowercase();
    
    // Check semantic groups first
    if let Some(group) = OBJECT_GROUPS.get(&query_lower) {
        return filter_by_classes(detections, &group.object_classes);
    }
    
    // Check for exact or fuzzy match
    let matching_classes: Vec<String> = COCO_CLASSES
        .iter()
        .filter(|class| {
            class.to_lowercase().contains(&query_lower) ||
            query_lower.contains(&class.to_lowercase())
        })
        .cloned()
        .collect();
    
    filter_by_classes(detections, &matching_classes)
}
```

## Future Enhancements

1. Custom object training (user-defined objects)
2. Object tracking across video frames
3. Scene classification (indoor/outdoor, day/night)
4. Object counting (e.g., "photos with 3+ people")
5. Spatial relationships (e.g., "person next to car")
6. Temporal analysis (e.g., "objects appearing together over time")
7. Export object data for external analysis
8. Integration with face detection for person-object relationships
