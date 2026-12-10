#!/usr/bin/env sh

# Path to the directory where you want to start searching
if [ -d "./tests/DragonLauncher/instances" ]; then
    root_dir="./tests/DragonLauncher/instances"
elif [ -d "./DragonLauncher/instances" ]; then
    root_dir="./DragonLauncher/instances"
else
    echo "Error: Neither './tests/DragonLauncher/instances' nor './DragonLauncher/instances' exists. Exiting."
    exit 1
fi

for entry in $(ls -1S "$root_dir"); do
    entry="$root_dir/$entry"
    if [ -d "$entry" ]; then # if directory
        find "$entry/libraries/natives" -type f \( -iname "*.so" -o -iname "*.dylib" -o -iname "*.dll" \) | while read dylib; do
            file_output=$(file "$dylib")
            stripped_output=$(echo "$file_output" | sed "s|$root_dir/||")
            echo "$stripped_output"
        done
    fi
done
