use crate::{agent_rating_repository::InMemoryAgentRatingRepository, agent_rating_service::AgentRatingService};

pub struct AgentRatingApplication {
    agent_rating_service: AgentRatingService
}

impl AgentRatingApplication {
    pub fn new() -> Self {
        let store = InMemoryAgentRatingRepository::new();
        let service = AgentRatingService::new(Box::new(store));

        return Self { agent_rating_service: service }
    }

    pub fn add_agent_rating(&mut self, agent_id: u32, rating: u8) {
        self.agent_rating_service.add_agent_rating(agent_id, rating);
    }

    pub fn get_agents_rating_desc(&self) {
        let result = self.agent_rating_service.get_agents_rating_desc();
        println!("{:?}", result);
    }
}