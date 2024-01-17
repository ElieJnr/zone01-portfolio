package functions

import (
	"bufio"
	"fmt"
	"os"
	"strconv"
)
// this function read the file passed in parameter
func Reader(fileneame string) []string{
	TabContent := []string{}
	file, err := os.Open(fileneame)
	if err != nil {
		fmt.Println("impossible to Read the indicated File")
	}
	defer file.Close()
	scanner := bufio.NewScanner(file)
	for scanner.Scan() {
		TabContent = append(TabContent, scanner.Text())
	}
	return TabContent
}

// this function check the file passed in parameter
func CheckFile(TabContent []string){
	fmt.Println("nbr of ant",CheckNbrAnt(TabContent))
}

// this function check the nbr of ant 
func CheckNbrAnt(TabContent []string) (NbrAnt int){
	count:=0
	for i:=range TabContent{
		if _,err:=strconv.Atoi(TabContent[i]); err == nil{
			if count == 0 {
				count ++
				NbrAnt,_=strconv.Atoi(TabContent[i])
			}else{
				fmt.Println("ERROR: invalid data format, invalid number of Ants")
				os.Exit(0)
			}
		}
	}
	return NbrAnt
 }