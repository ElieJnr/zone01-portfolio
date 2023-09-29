# Character Package README

## Overview

The `character` package provides a set of functions to process and display a specific character set based on a standard definition. The characters and their definitions are read from a `standard.txt` file. Users can input a string and the package will generate a visual representation based on the `standard.txt` specifications.

## Functions

- `Data()`: Reads the `standard.txt` file and returns its contents as a slice of strings.
  
- `Compare(s string)`: Accepts a string and returns a slice of integers corresponding to the positions in the `standard.txt` file. If an unauthorized character is used, it outputs an error message and exits the application.
  
- `Display()`: Takes the string argument provided when running the program and outputs its representation based on the `standard.txt` specifications. If a string has specific separators, it displays the content in separate sections.

## Usage Recommendations

1. Ensure you have a `standard.txt` file in the same directory as this package. This file should contain the character definitions used by the package.

2. When using the `Display()` function, you can input a string directly as an argument when running your program. It's vital to use either double quotes (`"`) or single quotes (`'`) around your text input. This ensures that the string is correctly parsed and prevents potential errors or unintended behaviors. For example:

   ```bash
   go run . "Your\ntext"
   ```

   Note: If you want to represent a newline, use the `\\n` sequence within your quoted string.

3. When the provided string contains unrecognized characters, the program will output "No authorized character" and exit.

## Contribution

Feel free to contribute to the package by sending pull requests or raising issues. When updating the character set, ensure to modify the `standard.txt` file accordingly.
