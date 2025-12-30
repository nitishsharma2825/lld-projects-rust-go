pub async fn create_sandwich<'a, T: Repository<Sandwich>>(repository: web::Data<T>, name: &'a str, ingredients: &'a Vec<&str>, sandwich_type: &SandwichType) -> Result<Sandwich, CreateError> {

    let ingredients = ingredients.iter().map(|item| item.to_string()).collect::<Vec<String>>();
    let sandwich = Sandwich::new(String::from(""), name.to_string(), ingredients, sandwich_type.clone())
        .map_err(|e| CreateError::InvalidData(e))?;

    if does_sandwich_exist(&repository, name).await {
        return Err(CreateError::Conflict(String::from("A sandwich with this name is already present")))
    }

    repository.create(sandwich).await
        .map_err(|e| return match e {
            RepoCreateError::InvalidData(e) => CreateError::InvalidData(format!("Invalid data: {}", e)),
            RepoCreateError::Unknown(e) => CreateError::Unknown(format!("Unknown error: {}", e)),
        })
}