package src

import (
	"github.com/nitishsharma/agent-rating-system/src/repositories"
	"github.com/nitishsharma/agent-rating-system/src/services"
)

type AgentRatingApplication struct {
	ratingService *services.AgentRatingService
}

func (app *AgentRatingApplication) AddAgentRating(agentId int32, rating int8) {
	app.ratingService.AddAgentRating(agentId, rating)
}

func (app *AgentRatingApplication) GetTopAgentsByRating() {
	result := app.ratingService.GetTopAgentsByRating()
	for _, agent := range result {
		println(agent)
	}
}

func BuildAgentRatingApplication() *AgentRatingApplication {
	agentRatingStore := repositories.NewInMemoryAgentRepository()
	agentRatingService := services.NewAgentRatingService(agentRatingStore)

	return &AgentRatingApplication{
		ratingService: agentRatingService,
	}
}
