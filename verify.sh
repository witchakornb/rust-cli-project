#!/bin/bash

# Create a test directory
mkdir -p test_files
cd test_files

# Create dummy files
touch test_image.jpg
touch test_doc.pdf
touch test_video.mp4
touch test_audio.mp3
touch test_archive.zip
touch test_code.rs
touch test_unknown.xyz

echo "Created test files:"
ls -F

cd ..

# Run dry-run first
echo -e "\nRunning dry-run..."
cargo run -- organize --path test_files --dry-run

# Check that files are still there
echo -e "\nChecking files after dry-run (should be unchanged):"
ls -F test_files

# Run actual organization
echo -e "\nRunning organization..."
cargo run -- organize --path test_files

# Check results
echo -e "\nChecking results:"
ls -F test_files
ls -F test_files/Images
ls -F test_files/Documents
ls -F test_files/Video
ls -F test_files/Audio
ls -F test_files/Archives
ls -F test_files/Code
ls -F test_files/Others

# Cleanup
# rm -rf test_files
