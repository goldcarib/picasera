use picasera_extension_api::*;

fn main() {
    run_extension(|input| {
        eprintln!("Extension started");
        eprintln!("Processing {} photos", input.photos.len());
        
        // TODO: Implement your extension logic here
        
        // Example: Process each photo
        for photo in &input.photos {
            eprintln!("Processing: {}", photo.path);
            // Your processing code here
        }
        
        // Return success
        Ok(success("Processing complete"))
    });
}
