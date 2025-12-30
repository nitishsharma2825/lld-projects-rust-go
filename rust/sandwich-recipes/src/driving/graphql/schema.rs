#[derive(Clone, Debug, GraphQLObject)]
#[graphql(description="A sandwich recipe")]
pub struct SandwichGraphQL {
    pub id: String,
    pub name: String,
    pub ingredients: Vec<String>,
    pub sandwich_type: SandwichTypeGraphQL,
    pub stars: i32
}

impl From<Sandwich> for SandwichGraphQL {

    fn from(s: Sandwich) -> Self {
       let sand_graph = SandwichGraphQL {
            id: s.id().value().clone().unwrap(),
            name: s.name().value().to_string(),
            ingredients: s.ingredients().value().clone(),
            sandwich_type: SandwichTypeGraphQL::from(s.sandwich_type().clone()),
            stars: s.stars().value(),
        };

        sand_graph
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, GraphQLEnum)]
#[graphql(description="A sandwich type")]
pub enum SandwichTypeGraphQL {
    Meat,
    Fish,
    Veggie,
    Undefined
}

impl From<SandwichType> for SandwichTypeGraphQL {

    fn from(s: SandwichType) -> Self {

        match s {
            SandwichType::Meat => SandwichTypeGraphQL::Meat,
            SandwichType::Fish => SandwichTypeGraphQL::Fish,
            SandwichType::Veggie => SandwichTypeGraphQL::Veggie,
            SandwichType::Undefined => SandwichTypeGraphQL::Undefined
        }
    }
}

pub struct Context {
    pub repository: Arc<dyn Repository<Sandwich> + Send + Sync>,
}

impl juniper::Context for Context {}

pub struct Query;

#[graphql_object(Context = Context)]
impl Query {

    #[graphql(description = "List of all sandwiches")]
    async fn sandwiches(context: &Context) -> FieldResult<Vec<SandwichGraphQL>> {

        let sandwiches = context.repository.find_all(empty_find_sandwich()).await
            .expect("Error finding sandwiches");

        let res: Vec<SandwichGraphQL> = sandwiches.into_iter()
            .map(|sandwich| SandwichGraphQL::from(sandwich))
            .collect();

        Ok(res)
    }
}

pub type Schema = RootNode<'static, Query, EmptyMutation<Context>, EmptySubscription<Context>>;

pub fn create_schema() -> Schema {
    Schema::new(Query, EmptyMutation::new(), EmptySubscription::new())
}