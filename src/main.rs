use crate::{jaccard::calculate_jaccard_similarity, tokenise::tokenise};

pub mod jaccard;
pub mod tokenise;

fn main() {
    let sentence1 = "AI is the future of technology";
    let sentence2 = "The future of AI is now";

    // Step 1: Tokenize both sentences
    let tokens1 = tokenise(sentence1);
    let tokens2 = tokenise(sentence2);

    println!("Sentence 1 Tokens: {:?}", tokens1);
    // -> ["ai", "is", "the", "future", "of", "technology"]
    
    println!("Sentence 2 Tokens: {:?}", tokens2);
    // -> ["the", "future", "of", "ai", "is", "now"]

    // Step 2: Calculate similarity
    let similarity = calculate_jaccard_similarity(&tokens1, &tokens2);

    println!("\nJaccard Similarity: {:.4}", similarity);
    // Expected output: Jaccard Similarity: 0.7143
}
