#!/bin/bash
rm -rf test_collision
mkdir -p test_collision/Images
touch test_collision/test.jpg
touch test_collision/Images/test.jpg
echo "Content 1" > test_collision/test.jpg
echo "Content 2" > test_collision/Images/test.jpg

echo "Before:"
cat test_collision/test.jpg
cat test_collision/Images/test.jpg

# Get today's date
TODAY=$(date +%Y-%m-%d)

cargo run -- organize --path test_collision

echo "After:"
# Content 2 should remain in Images/test.jpg
# Content 1 should be in Images/test_$TODAY.jpg
echo "Images/test.jpg content:"
cat test_collision/Images/test.jpg
echo "Images/test_$TODAY.jpg content:"
cat "test_collision/Images/test_$TODAY.jpg"
