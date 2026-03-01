fn most_frequent_word(text: &str) -> (String, usize) {

    //First, we need to grab all the words and exclude the whitespaces
    //Won't be changed so don't make it mutable
    let words:Vec<&str> = text.split_whitespace().collect();

    //We can now create parallel arrays so the word and its count aligns
    let mut unique_words:Vec<&str> = Vec::new();
    let mut count:Vec<usize> = Vec::new();

    //Now, we need to iterate through all the words and get their information
    for word in words {
        //Keep track of which words have been identified
        let mut found = false;

        //If the word has been found, update the count
        for i in 0..unique_words.len() {
            if word == unique_words[i] {
                //Must update through a reference, otherwise ownership could be lost
                let counter_ref = &mut count[i];
                *counter_ref += 1;
                found = true;
                break;
            }

        }

        //If the word hasn't been found, push it onto vector and update counter
        if !found {
            unique_words.push(word);
            count.push(1);
        }

        }

        //Now, we need to find the word with the highest count
        let mut max_count = 0;
        let mut max_word = String::new();
            
        for i in 0..count.len() {
            if count[i] > max_count {
                max_count = count[i];
                //Must be updated to string since we're initially pointing to a reference
                max_word = unique_words[i].to_string();
            }
        }
            
        (max_word, max_count)
    
}


fn main() {
    let text = "the quick brown fox jumps over the lazy dog the quick brown fox";
    let (word, count) = most_frequent_word(text);
    println!("Most frequent word: \"{}\" ({} times)", word, count);
}
