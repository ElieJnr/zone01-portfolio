package readnwrite

import (
	"bufio"
	"fmt"
	"go-reloaded/functions"
	"log"
	"os"
)

func ReadnWrite(inputFile, outputFile string) {
	input, err := os.Open(inputFile)
	if err != nil {
		log.Fatalf("Error opening input file: %v", err)
	}
	defer input.Close()

	output, err := os.Create(outputFile)
	if err != nil {
		log.Fatalf("Error creating output file: %v", err)
	}
	defer output.Close()

	scanner := bufio.NewScanner(input)
	for scanner.Scan() {
		line := scanner.Text()
		Result := functions.Execute(line)
		line = functions.Execute(Result)
		line = functions.Execute(line)
		fmt.Fprintln(output, line)
	}

	if err := scanner.Err(); err != nil {
		log.Fatalf("Error scanning input: %v", err)
	}
}
