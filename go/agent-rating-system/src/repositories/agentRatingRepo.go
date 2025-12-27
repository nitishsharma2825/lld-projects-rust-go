package repositories

import (
	"sort"
)

type AgentRatingRepository interface {
	AddAgentRating(int32, int8)
	GetTopAgentsByRating() []int32
}

type InMemoryAgentRepository struct {
	ratings map[int32]int8
}

func NewInMemoryAgentRepository() *InMemoryAgentRepository {
	return &InMemoryAgentRepository{
		ratings: make(map[int32]int8),
	}
}

func (store *InMemoryAgentRepository) AddAgentRating(agentId int32, rating int8) {
	store.ratings[agentId] += rating
}

func (store *InMemoryAgentRepository) GetTopAgentsByRating() []int32 {
	type kv struct {
		agentId int32
		rating  int8
	}

	var sortedRatings []kv
	for k, v := range store.ratings {
		sortedRatings = append(sortedRatings, kv{k, v})
	}

	// sort slice by rating in desc
	sort.Slice(sortedRatings, func(i, j int) bool {
		return sortedRatings[i].rating > sortedRatings[j].rating
	})

	var ans []int32
	for _, agent := range sortedRatings {
		ans = append(ans, agent.agentId)
	}

	return ans
}
