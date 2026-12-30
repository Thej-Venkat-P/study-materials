// Package reportutils is the "before" version of the lesson. It works, but it was written with
// habits from other languages. The "after" version is package sales.
package reportutils

import (
	"errors"
	"fmt"
	"os"
	"sort"
	"strconv"
	"strings"
)

type ReportManagerInterface interface {
	GetTitle() string
	SetTitle(title string)
	GenerateReport() (string, error)
}

type ReportManagerImpl struct {
	filePath string
	title    string
	maxRows  int
}

func NewReportManager(filePath string, title string, maxRows int) ReportManagerInterface {
	return &ReportManagerImpl{filePath: filePath, title: title, maxRows: maxRows}
}

func (manager *ReportManagerImpl) GetTitle() string { return manager.title }

func (manager *ReportManagerImpl) SetTitle(title string) { manager.title = title }

func (manager *ReportManagerImpl) GenerateReport() (string, error) {
	fileData, err := os.ReadFile(manager.filePath)
	if err == nil {
		totalsByProduct := make(map[string]int)
		for _, currentLine := range strings.Split(string(fileData), "\n") {
			parts := strings.Split(currentLine, ",")
			if len(parts) == 3 {
				count, err := strconv.Atoi(parts[1])
				if err == nil {
					cents, err := strconv.Atoi(parts[2])
					if err == nil {
						totalsByProduct[parts[0]] = totalsByProduct[parts[0]] + count*cents
					} else {
						return "", errors.New("parsing cents failed")
					}
				} else {
					return "", errors.New("parsing count failed")
				}
			}
		}
		productNames := make([]string, 0)
		for productName := range totalsByProduct {
			productNames = append(productNames, productName)
		}
		sort.Strings(productNames)
		result := ""
		if manager.title != "" {
			result = result + manager.title + "\n"
		}
		for index, productName := range productNames {
			if manager.maxRows == 0 || index < manager.maxRows {
				result = result + fmt.Sprintf("%-8s%6.2f\n", productName, float64(totalsByProduct[productName])/100)
			}
		}
		return result, nil
	} else {
		return "", errors.New("reading file failed")
	}
}
