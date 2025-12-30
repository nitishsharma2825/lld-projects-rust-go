pub async fn sandwiches_graph<T: Repository<Sandwich> + Send + Sync + 'static>(
    repository: web::Data<T>,
    schema: web::Data<Schema>,
    graph_request: web::Json<GraphQLRequest>,
) -> Result<HttpResponse, Error> {
    let ctx = Context {
        repository: repository.into_inner(),
    };

    let res = graph_request.execute(&schema, &ctx).await;

    Ok(HttpResponse::Ok().json(res))
}