package main

import (
	"bufio"
	"fmt"
	"os"
	"strconv"
	"strings"

	"github.com/nitishsharma/agent-rating-system/src"
)

func main() {
	application := src.BuildAgentRatingApplication()
	scanner := bufio.NewScanner(os.Stdin)

	for scanner.Scan() {
		line := scanner.Text()
		fields := strings.Fields(line)

		command := strings.ToLower(fields[0])
		switch command {
		case "add":
			agentId, _ := strconv.Atoi(fields[1])
			rating, _ := strconv.Atoi(fields[2])
			application.AddAgentRating(int32(agentId), int8(rating))
		case "top":
			application.GetTopAgentsByRating()
		default:
			fmt.Println("command not supported")
		}
	}
}
