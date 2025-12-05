# Object Detection Spec

## Overview

This spec defines automatic object and activity detection for Picasero using YOLO (You Only Look Once) computer vision. The feature enables users to:

- Automatically detect 80+ object types in photos (people, animals, vehicles, etc.)
- Filter photos by detected objects
- Manually add or correct object tags
- Get activity suggestions based on object combinations (fishing, cooking, sports, etc.)
- Search photos using natural language (e.g., "animals", "vehicles", "outdoor")

## Technology Stack

- **Object Detection**: YOLO (YOLOv5s or YOLOv8n)
- **Runtime**: tract-onnx (pure Rust) or ort (ONNX Runtime bindings)
- **Model**: Pre-trained on COCO dataset (80 classes)
- **Processing**: Background worker with progress tracking

## Key Features

### 1. Automatic Object Detection
- Detects 80 COCO object classes
- Provides bounding boxes and confidence scores
- Runs as background task during indexing
- Resumable after app restart

### 2. Object Filtering
- Multi-select object class filters
- Photo count per object class
- Semantic grouping (e.g., "animals" includes dog, cat, bird, etc.)
- Clear filter to show all photos

### 3. Manual Tagging
- Click to add manual object tags
- Remove incorrect automatic detections
- Visual distinction between automatic and manual tags
- Persistent across app restarts

### 4. Activity Suggestions
- Rule-based activity detection (fishing, cooking, sports, etc.)
- Based on object combinations
- Accept/reject suggestions
- Learn from rejections

### 5. Semantic Search
- Natural language queries ("animals", "vehicles", "outdoor")
- Fuzzy matching
- Highlight matching objects in results
- Search suggestions

## Object Classes (COCO Dataset)

The system can detect 80 object classes including:

**People & Animals**: person, dog, cat, bird, horse, sheep, cow, elephant, bear, zebra, giraffe

**Vehicles**: car, truck, bus, motorcycle, bicycle, airplane, boat, train

**Sports**: frisbee, skis, snowboard, sports ball, kite, baseball bat, skateboard, surfboard, tennis racket

**Kitchen**: bottle, wine glass, cup, fork, knife, spoon, bowl

**Furniture**: chair, couch, bed, dining table, toilet

**Electronics**: tv, laptop, mouse, keyboard, cell phone

**And more**: See design.md for complete list

## Activity Detection Rules

Example activities that can be detected:

- **Fishing**: person + boat/surfboard
- **Cooking**: person + oven/microwave/bowl/knife
- **Sports**: person + sports ball/frisbee/skateboard
- **Dining**: person + dining table + food items
- **Working**: person + laptop/keyboard/mouse
- **Outdoor**: person + outdoor objects (bench, kite, etc.)

## Performance Characteristics

- **Model Size**: ~6-7 MB (YOLOv5s/YOLOv8n)
- **Detection Speed**: ~100-150 FPS on modern hardware
- **Memory Usage**: ~200-300 MB during detection
- **Background Processing**: Non-blocking, pausable/resumable
- **Batch Size**: 10 photos at a time

## Implementation Status

- [ ] Requirements: Complete
- [ ] Design: Complete
- [ ] Tasks: Complete (27 tasks, 14 optional test tasks)
- [ ] Implementation: Not started

## Getting Started

To begin implementing this feature:

1. Open `.kiro/specs/object-detection/tasks.md`
2. Click "Start task" next to Task 1: Set up YOLO object detection library
3. Follow the implementation plan sequentially

## Related Specs

- **Face Detection** (`.kiro/specs/face-detection/`): Complementary feature for detecting and tagging people
- **Color Filtering** (implemented): Can be combined with object filters
- **Location Filtering** (implemented): Can be combined with object filters

## Future Enhancements

- Custom object training (user-defined objects)
- Object tracking across video frames
- Scene classification (indoor/outdoor, day/night)
- Object counting (e.g., "photos with 3+ people")
- Spatial relationships (e.g., "person next to car")
- Integration with face detection for person-object relationships

## Notes

- Object detection is optional and can be disabled in settings
- Detection runs in background and doesn't block UI
- Manual tags override automatic detections
- Activity suggestions learn from user feedback
- All data stored locally (no cloud processing)
