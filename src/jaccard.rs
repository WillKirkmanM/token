use std::collections::HashSet;

/// Calculates the Jaccard Similarity between two slices of tokens.
pub fn calculate_jaccard_similarity(tokens1: &[String], tokens2: &[String]) -> f64 {
    // Convert token vectors to HashSets for efficient operations
    let set1: HashSet<_> = tokens1.iter().collect();
    let set2: HashSet<_> = tokens2.iter().collect();

    // Calculate the size of the intersection and union
    let intersection_size = set1.intersection(&set2).count() as f64;
    let union_size = set1.union(&set2).count() as f64;

    // Avoid division by zero if both sets are empty
    if union_size == 0.0 {
        return 1.0; // Two empty sets are perfectly similar
    }

    // Jaccard Similarity formula
    intersection_size / union_size
}