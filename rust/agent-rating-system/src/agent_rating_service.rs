use crate::agent_rating_repository::AgentRatingRepository;

pub struct AgentRatingService {
    agent_rating_store: Box<dyn AgentRatingRepository>
}

impl AgentRatingService {
    pub fn new(store: Box<dyn AgentRatingRepository>) -> Self {
        return AgentRatingService { agent_rating_store: store }
    } 

    pub fn add_agent_rating(&mut self, agent_id: u32, rating: u8) {
        self.agent_rating_store.add_agent_rating(agent_id, rating);
    }

    pub fn get_agents_rating_desc(&self) -> Vec<u32> {
        self.agent_rating_store.get_agents_rating_desc()
    }
}