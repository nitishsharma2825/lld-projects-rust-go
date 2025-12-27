use std::collections::HashMap;

pub trait AgentRatingRepository {
    fn add_agent_rating(&mut self, agent_id: u32, rating: u8);
    fn get_agents_rating_desc(&self) -> Vec<u32>;
}

struct KV {
    key: u32,
    val: u8,
}

pub struct InMemoryAgentRatingRepository {
    store: HashMap<u32, u8>
}

impl InMemoryAgentRatingRepository {
    pub fn new() -> Self{
        InMemoryAgentRatingRepository {
            store: HashMap::new()
        }
    }
}

impl AgentRatingRepository for InMemoryAgentRatingRepository {
    fn add_agent_rating(&mut self, agent_id: u32, rating: u8) {
        let mut cur_rating = rating;
        if self.store.get(&agent_id).is_some() {
            cur_rating = self.store.get(&agent_id).cloned().unwrap() + rating;
        }

        self.store.insert(agent_id, cur_rating);
    }

    fn get_agents_rating_desc(&self) -> Vec<u32> {
        let mut ans = Vec::<KV>::new();
        for (k, v) in self.store.iter() {
            ans.push(KV { key: *k, val: *v});
        }

        ans.sort_by(|a, b| b.val.cmp(&a.val));
        let mut ans2 = Vec::new();
        for k in ans {
            ans2.push(k.key);
        }

        return ans2;
    }
}