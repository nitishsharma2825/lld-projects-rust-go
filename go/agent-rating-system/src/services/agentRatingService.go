package services

import "github.com/nitishsharma/agent-rating-system/src/repositories"

type AgentRatingService struct {
	store repositories.AgentRatingRepository
}

func NewAgentRatingService(store repositories.AgentRatingRepository) *AgentRatingService {
	return &AgentRatingService{
		store: store,
	}
}

func (svc *AgentRatingService) AddAgentRating(agentId int32, rating int8) {
	svc.store.AddAgentRating(agentId, rating)
}

func (svc *AgentRatingService) GetTopAgentsByRating() []int32 {
	return svc.store.GetTopAgentsByRating()
}
