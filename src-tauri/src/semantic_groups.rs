use lazy_static::lazy_static;
use std::collections::HashMap;

/// Semantic object group definition
#[derive(Debug, Clone)]
pub struct ObjectGroup {
    pub group_name: String,
    pub object_classes: Vec<String>,
}

lazy_static! {
    /// Predefined semantic object groups
    pub static ref SEMANTIC_GROUPS: HashMap<String, Vec<String>> = {
        let mut groups = HashMap::new();

        // Animals
        groups.insert(
            "animals".to_string(),
            vec![
                "bird", "cat", "dog", "horse", "sheep", "cow", "elephant",
                "bear", "zebra", "giraffe",
            ]
            .iter()
            .map(|s| s.to_string())
            .collect(),
        );

        // Pets
        groups.insert(
            "pets".to_string(),
            vec!["dog", "cat", "bird"]
                .iter()
                .map(|s| s.to_string())
                .collect(),
        );

        // Vehicles
        groups.insert(
            "vehicles".to_string(),
            vec![
                "bicycle", "car", "motorcycle", "airplane", "bus", "train",
                "truck", "boat",
            ]
            .iter()
            .map(|s| s.to_string())
            .collect(),
        );

        // Outdoor
        groups.insert(
            "outdoor".to_string(),
            vec![
                "bench", "traffic light", "fire hydrant", "stop sign",
                "parking meter", "kite",
            ]
            .iter()
            .map(|s| s.to_string())
            .collect(),
        );

        // Sports
        groups.insert(
            "sports".to_string(),
            vec![
                "frisbee", "skis", "snowboard", "sports ball", "kite",
                "baseball bat", "baseball glove", "skateboard", "surfboard",
                "tennis racket",
            ]
            .iter()
            .map(|s| s.to_string())
            .collect(),
        );

        // Kitchen
        groups.insert(
            "kitchen".to_string(),
            vec![
                "bottle", "wine glass", "cup", "fork", "knife", "spoon", "bowl",
                "banana", "apple", "sandwich", "orange", "broccoli", "carrot",
                "hot dog", "pizza", "donut", "cake",
            ]
            .iter()
            .map(|s| s.to_string())
            .collect(),
        );

        // Food
        groups.insert(
            "food".to_string(),
            vec![
                "banana", "apple", "sandwich", "orange", "broccoli", "carrot",
                "hot dog", "pizza", "donut", "cake",
            ]
            .iter()
            .map(|s| s.to_string())
            .collect(),
        );

        // Furniture
        groups.insert(
            "furniture".to_string(),
            vec![
                "chair", "couch", "potted plant", "bed", "dining table", "toilet",
            ]
            .iter()
            .map(|s| s.to_string())
            .collect(),
        );

        // Electronics
        groups.insert(
            "electronics".to_string(),
            vec![
                "tv", "laptop", "mouse", "remote", "keyboard", "cell phone",
                "microwave", "oven", "toaster", "sink", "refrigerator",
            ]
            .iter()
            .map(|s| s.to_string())
            .collect(),
        );

        // Accessories
        groups.insert(
            "accessories".to_string(),
            vec!["backpack", "umbrella", "handbag", "tie", "suitcase"]
                .iter()
                .map(|s| s.to_string())
                .collect(),
        );

        groups
    };

    /// Plural to singular mappings
    pub static ref PLURAL_MAPPINGS: HashMap<String, String> = {
        let mut mappings = HashMap::new();
        mappings.insert("animals".to_string(), "animal".to_string());
        mappings.insert("pets".to_string(), "pet".to_string());
        mappings.insert("vehicles".to_string(), "vehicle".to_string());
        mappings.insert("cars".to_string(), "car".to_string());
        mappings.insert("dogs".to_string(), "dog".to_string());
        mappings.insert("cats".to_string(), "cat".to_string());
        mappings.insert("birds".to_string(), "bird".to_string());
        mappings.insert("people".to_string(), "person".to_string());
        mappings.insert("horses".to_string(), "horse".to_string());
        mappings
    };
}

/// Search for object classes matching a query
/// Supports semantic groups, exact matches, and fuzzy matching
pub fn search_objects(query: &str, all_classes: &[String]) -> Vec<String> {
    let query_lower = query.to_lowercase().trim().to_string();

    // Check if it's a semantic group
    if let Some(classes) = SEMANTIC_GROUPS.get(&query_lower) {
        return classes.clone();
    }

    // Check plural mappings
    if let Some(singular) = PLURAL_MAPPINGS.get(&query_lower) {
        if let Some(classes) = SEMANTIC_GROUPS.get(singular) {
            return classes.clone();
        }
    }

    // Exact match
    if all_classes.contains(&query_lower) {
        return vec![query_lower];
    }

    // Fuzzy match - contains query or query contains class
    let mut matches: Vec<String> = all_classes
        .iter()
        .filter(|class| {
            let class_lower = class.to_lowercase();
            class_lower.contains(&query_lower) || query_lower.contains(&class_lower)
        })
        .cloned()
        .collect();

    matches.sort();
    matches.dedup();
    matches
}

/// Get all semantic group names
pub fn get_semantic_groups() -> Vec<String> {
    let mut groups: Vec<String> = SEMANTIC_GROUPS.keys().cloned().collect();
    groups.sort();
    groups
}

/// Get classes for a specific semantic group
pub fn get_group_classes(group_name: &str) -> Option<Vec<String>> {
    SEMANTIC_GROUPS.get(&group_name.to_lowercase()).cloned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_semantic_group_lookup() {
        let classes = get_group_classes("animals");
        assert!(classes.is_some());
        let classes = classes.unwrap();
        assert!(classes.contains(&"dog".to_string()));
        assert!(classes.contains(&"cat".to_string()));
    }

    #[test]
    fn test_search_semantic_group() {
        let all_classes: Vec<String> = vec!["dog", "cat", "car"]
            .iter()
            .map(|s| s.to_string())
            .collect();

        let results = search_objects("animals", &all_classes);
        assert!(results.len() > 0);
        assert!(results.contains(&"dog".to_string()));
    }

    #[test]
    fn test_search_exact_match() {
        let all_classes: Vec<String> = vec!["dog", "cat", "car"]
            .iter()
            .map(|s| s.to_string())
            .collect();

        let results = search_objects("dog", &all_classes);
        assert_eq!(results.len(), 1);
        assert_eq!(results[0], "dog");
    }

    #[test]
    fn test_search_fuzzy_match() {
        let all_classes: Vec<String> = vec!["dog", "cat", "car"]
            .iter()
            .map(|s| s.to_string())
            .collect();

        let results = search_objects("ca", &all_classes);
        assert!(results.contains(&"cat".to_string()) || results.contains(&"car".to_string()));
    }

    #[test]
    fn test_plural_mapping() {
        let all_classes: Vec<String> = vec!["dog", "cat"]
            .iter()
            .map(|s| s.to_string())
            .collect();

        let results = search_objects("animals", &all_classes);
        assert!(results.len() > 0);
    }
}
