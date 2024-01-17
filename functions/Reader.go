package functions

import (
	"bufio"
	"fmt"
	"os"
	"strconv"
	"strings"
)

// this function read the file passed in parameter
func Reader(fileneame string) []string{
	TabContent := []string{}
	file, err := os.Open(fileneame)
	if err != nil {
		fmt.Println("ERROR: invalid data format, impossible to read",fileneame)
		os.Exit(0)
	}
	defer file.Close()
	scanner := bufio.NewScanner(file)
	for scanner.Scan() {
		if scanner.Text()!=" "{
			TabContent = append(TabContent, scanner.Text())
		}else{
			fmt.Println("ERROR: invalid data format, espace detected")
			os.Exit(0)
		}
	}
	for i:=range TabContent{
		TabContent[i]=strings.TrimSpace(TabContent[i])
	}
	return TabContent
}

// this function check the file passed in parameter
func CheckFile(TabContent []string){
	fmt.Println("nbr of ant",CheckNbrAnt(TabContent))
	fmt.Println("the links")
	link:=Checklink(TabContent)
	
	for i:=range link{
		fmt.Println(link[i])
	}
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
	if count ==0{
		fmt.Println("ERROR: invalid data format, no Ants found")
		os.Exit(0)
	}
	return NbrAnt
 }

// this function scan the file and return all links
 func Checklink(TabContent []string)[]string{
	Tablink:= []string{}
	for i:=range TabContent{
		if strings.Contains(TabContent[i],"-"){
			count:=0
			for j:=range TabContent[i]{
				if TabContent[i][j]=='-'{
					count++
				}
			}
			if count==1 {
				Tablink=append(Tablink, TabContent[i])
			}else{
				fmt.Println("ERROR: invalid data format, invalid link detected,too much -")
				os.Exit(0)
			}
		}
	}
	for i :=range Tablink{
		if strings.Contains((Tablink[i]), " ") {
			fmt.Println("ERROR: invalid data format, invalid link detected,espace between")
				os.Exit(0)
		}
	}
	return Tablink
}