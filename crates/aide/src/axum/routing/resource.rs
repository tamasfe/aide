//! Resource-style routing for Axum.

use super::*;
use crate::{axum::ApiRouter, operation::OperationHandler};

/// A wrapper over [`axum_extra::routing::Resource`] that adds
/// API documentation-specific features.
#[derive(Debug)]
#[must_use]
pub struct ApiResource<S = ()> {
    pub(crate) name: String,
    pub(crate) router: ApiRouter<S>,
}

impl<S> ApiResource<S>
where
    S: Clone + Send + Sync + 'static,
{
    /// Create an `ApiResource` with the given name.
    ///
    /// All routes will be nested at `/{resource_name}`.
    pub fn named(resource_name: &str) -> Self {
        Self {
            name: resource_name.to_owned(),
            router: ApiRouter::new(),
        }
    }

    /// Add a handler at `GET /{resource_name}`.
    pub fn index<H, I, O, T>(self, handler: H) -> Self
    where
        H: Handler<T, S> + OperationHandler<I, O>,
        T: 'static,
        I: OperationInput,
        O: OperationOutput,
    {
        self.index_with(handler, |t| t)
    }

    /// Add a handler at `GET /{resource_name}`.
    ///
    /// This method additionally accepts a transform function. See [`crate::axum`] for more details.
    pub fn index_with<H, I, O, T, F>(self, handler: H, transform: F) -> Self
    where
        H: Handler<T, S> + OperationHandler<I, O>,
        T: 'static,
        I: OperationInput,
        O: OperationOutput,
        F: FnOnce(TransformOperation<'_>) -> TransformOperation<'_>,
    {
        let path = self.index_create_path();
        self.api_route(&path, get_with(handler, transform))
    }

    /// Add a handler at `POST /{resource_name}`.
    pub fn create<H, I, O, T>(self, handler: H) -> Self
    where
        H: Handler<T, S> + OperationHandler<I, O>,
        T: 'static,
        I: OperationInput,
        O: OperationOutput,
    {
        self.create_with(handler, |t| t)
    }

    /// Add a handler at `POST /{resource_name}`.
    ///
    /// This method additionally accepts a transform function. See [`crate::axum`] for more details.
    pub fn create_with<H, I, O, T, F>(self, handler: H, transform: F) -> Self
    where
        H: Handler<T, S> + OperationHandler<I, O>,
        T: 'static,
        I: OperationInput,
        O: OperationOutput,
        F: FnOnce(TransformOperation<'_>) -> TransformOperation<'_>,
    {
        let path = self.index_create_path();
        self.api_route(&path, post_with(handler, transform))
    }

    /// Add a handler at `GET /{resource_name}/new`.
    pub fn new<H, I, O, T>(self, handler: H) -> Self
    where
        H: Handler<T, S> + OperationHandler<I, O>,
        T: 'static,
        I: OperationInput,
        O: OperationOutput,
    {
        self.new_with(handler, |t| t)
    }

    /// Add a handler at `GET /{resource_name}/new`.
    ///
    /// This method additionally accepts a transform function. See [`crate::axum`] for more details.
    pub fn new_with<H, I, O, T, F>(self, handler: H, transform: F) -> Self
    where
        H: Handler<T, S> + OperationHandler<I, O>,
        T: 'static,
        I: OperationInput,
        O: OperationOutput,
        F: FnOnce(TransformOperation<'_>) -> TransformOperation<'_>,
    {
        let path = format!("/{}/new", self.name);
        self.api_route(&path, get_with(handler, transform))
    }

    /// Add a handler at `GET /<resource_name>/{<resource_name>_id}`.
    ///
    /// For example when the resources are posts: `GET /post/{post_id}`.
    pub fn show<H, I, O, T>(self, handler: H) -> Self
    where
        H: Handler<T, S> + OperationHandler<I, O>,
        T: 'static,
        I: OperationInput,
        O: OperationOutput,
    {
        self.show_with(handler, |t| t)
    }

    /// Add a handler at `GET /<resource_name>/{<resource_name>_id}`.
    ///
    /// For example when the resources are posts: `GET /post/{post_id}`.
    ///
    /// This method additionally accepts a transform function. See [`crate::axum`] for more details.
    pub fn show_with<H, I, O, T, F>(self, handler: H, transform: F) -> Self
    where
        H: Handler<T, S> + OperationHandler<I, O>,
        T: 'static,
        I: OperationInput,
        O: OperationOutput,
        F: FnOnce(TransformOperation<'_>) -> TransformOperation<'_>,
    {
        let path = self.show_update_destroy_path();
        self.api_route(&path, get_with(handler, transform))
    }

    /// Add a handler at `GET /<resource_name>/{<resource_name>_id}/edit`.
    ///
    /// For example when the resources are posts: `GET /post/{post_id}/edit`.
    pub fn edit<H, I, O, T>(self, handler: H) -> Self
    where
        H: Handler<T, S> + OperationHandler<I, O>,
        T: 'static,
        I: OperationInput,
        O: OperationOutput,
    {
        self.edit_with(handler, |t| t)
    }

    /// Add a handler at `GET /<resource_name>/{<resource_name>_id}/edit`.
    ///
    /// For example when the resources are posts: `GET /post/{post_id}/edit`.
    ///
    /// This method additionally accepts a transform function. See [`crate::axum`] for more details.
    pub fn edit_with<H, I, O, T, F>(self, handler: H, transform: F) -> Self
    where
        H: Handler<T, S> + OperationHandler<I, O>,
        T: 'static,
        I: OperationInput,
        O: OperationOutput,
        F: FnOnce(TransformOperation<'_>) -> TransformOperation<'_>,
    {
        let path = format!("/{0}/{{{0}_id}}/edit", self.name);
        self.api_route(&path, get_with(handler, transform))
    }

    /// Add a handler at `PUT or PATCH /<resource_name>/{<resource_name>_id}`.
    ///
    /// For example when the resources are posts: `PUT /post/{post_id}`.
    pub fn update<H, I, O, T>(self, handler: H) -> Self
    where
        H: Handler<T, S> + OperationHandler<I, O>,
        T: 'static,
        I: OperationInput,
        O: OperationOutput,
    {
        self.update_with(handler, |t| t)
    }

    /// Add a handler at `PUT or PATCH /<resource_name>/{<resource_name>_id}`.
    ///
    /// For example when the resources are posts: `PUT /post/{post_id}`.
    ///
    /// This method additionally accepts a transform function. See [`crate::axum`] for more details.
    ///
    /// The transformed operation is used for both `PUT` and `PATCH`. If the transform function sets
    /// an operation ID, both operations will have the same ID. Use
    /// [`ApiRouter::with_path_items`] to set a different ID for each operation.
    pub fn update_with<H, I, O, T, F>(self, handler: H, transform: F) -> Self
    where
        H: Handler<T, S> + OperationHandler<I, O>,
        T: 'static,
        I: OperationInput,
        O: OperationOutput,
        F: FnOnce(TransformOperation<'_>) -> TransformOperation<'_>,
    {
        let path = self.show_update_destroy_path();
        let mut method_router = put_with(handler.clone(), transform);
        // If the transform hides the PUT operation, it won't be in
        // method_router.operations. In that case, we want to hide the PATCH
        // operation too.
        if let Some(operation) = method_router.operations.get("put").cloned() {
            method_router.operations.insert("patch", operation);
        }
        method_router.router = method_router.router.patch(handler);
        self.api_route(&path, method_router)
    }

    /// Add a handler at `DELETE /<resource_name>/{<resource_name>_id}`.
    ///
    /// For example when the resources are posts: `DELETE /post/{post_id}`.
    pub fn destroy<H, I, O, T>(self, handler: H) -> Self
    where
        H: Handler<T, S> + OperationHandler<I, O>,
        T: 'static,
        I: OperationInput,
        O: OperationOutput,
    {
        self.destroy_with(handler, |t| t)
    }

    /// Add a handler at `DELETE /<resource_name>/{<resource_name>_id}`.
    ///
    /// For example when the resources are posts: `DELETE /post/{post_id}`.
    ///
    /// This method additionally accepts a transform function. See [`crate::axum`] for more details.
    pub fn destroy_with<H, I, O, T, F>(self, handler: H, transform: F) -> Self
    where
        H: Handler<T, S> + OperationHandler<I, O>,
        T: 'static,
        I: OperationInput,
        O: OperationOutput,
        F: FnOnce(TransformOperation<'_>) -> TransformOperation<'_>,
    {
        let path = self.show_update_destroy_path();
        self.api_route(&path, delete_with(handler, transform))
    }

    fn index_create_path(&self) -> String {
        format!("/{}", self.name)
    }

    fn show_update_destroy_path(&self) -> String {
        format!("/{0}/{{{0}_id}}", self.name)
    }

    fn api_route(mut self, path: &str, method_router: ApiMethodRouter<S>) -> Self {
        self.router = self.router.api_route(path, method_router);
        self
    }
}

impl<S> From<ApiResource<S>> for ApiRouter<S> {
    fn from(resource: ApiResource<S>) -> Self {
        resource.router
    }
}

#[cfg(test)]
#[allow(clippy::unused_async)]
mod tests {
    use super::ApiResource;
    use crate::{axum::ApiRouter, openapi::Operation};
    use axum::{body::Body, extract::Path};
    use http::{Method, Request};
    use tower_service::Service;

    async fn test_handler() {}

    fn operations<'a>(app: &'a ApiRouter, path: &str) -> Vec<(&'a str, &'a Operation)> {
        app.paths
            .get(path)
            .expect(&format!("should contain {path}"))
            .iter()
            .collect()
    }

    fn methods<'a>(app: &'a ApiRouter, path: &str) -> Vec<&'a str> {
        operations(app, path)
            .into_iter()
            .map(|(method, _)| method)
            .collect()
    }

    fn summaries<'a>(app: &'a ApiRouter, path: &str) -> Vec<(&'a str, Option<&'a str>)> {
        operations(app, path)
            .into_iter()
            .map(|(method, operation)| (method, operation.summary.as_deref()))
            .collect()
    }

    #[test]
    fn test_resource_routes_are_documented() {
        let users = ApiResource::named("users")
            .index(test_handler)
            .create(test_handler)
            .new(test_handler)
            .show(test_handler)
            .edit(test_handler)
            .update(test_handler)
            .destroy(test_handler);

        let app: ApiRouter = ApiRouter::new().merge(users);

        assert_eq!(app.paths.len(), 4);
        assert_eq!(methods(&app, "/users"), ["get", "post"]);
        assert_eq!(methods(&app, "/users/new"), ["get"]);
        assert_eq!(
            methods(&app, "/users/{users_id}"),
            ["get", "put", "delete", "patch"]
        );
        assert_eq!(methods(&app, "/users/{users_id}/edit"), ["get"]);
    }

    #[test]
    fn test_resource_transforms_are_applied() {
        let users = ApiResource::named("users")
            .index_with(test_handler, |op| op.summary("index"))
            .create_with(test_handler, |op| op.summary("create"))
            .new_with(test_handler, |op| op.summary("new"))
            .show_with(test_handler, |op| op.summary("show"))
            .edit_with(test_handler, |op| op.summary("edit"))
            .update_with(test_handler, |op| op.summary("update"))
            .destroy_with(test_handler, |op| op.summary("destroy"));

        let app: ApiRouter = ApiRouter::new().merge(users);

        assert_eq!(
            summaries(&app, "/users"),
            [("get", Some("index")), ("post", Some("create"))]
        );
        assert_eq!(summaries(&app, "/users/new"), [("get", Some("new"))]);
        assert_eq!(
            summaries(&app, "/users/{users_id}"),
            [
                ("get", Some("show")),
                ("put", Some("update")),
                ("delete", Some("destroy")),
                ("patch", Some("update")),
            ]
        );
        assert_eq!(
            summaries(&app, "/users/{users_id}/edit"),
            [("get", Some("edit"))]
        );
    }

    #[test]
    fn test_hidden_update_is_not_documented() {
        let users = ApiResource::named("users").update_with(test_handler, |op| op.hidden(true));

        let app: ApiRouter = ApiRouter::new().merge(users);

        assert!(methods(&app, "/users/{users_id}").is_empty());
    }

    // This test is basically copied from axum_extra/src/routing/resource.rs
    #[tokio::test]
    async fn works() {
        let users = ApiResource::named("users")
            .index(|| async { "users#index" })
            .create(|| async { "users#create" })
            .new(|| async { "users#new" })
            .show(|Path(id): Path<u64>| async move { format!("users#show id={id}") })
            .edit(|Path(id): Path<u64>| async move { format!("users#edit id={id}") })
            .update(|Path(id): Path<u64>| async move { format!("users#update id={id}") })
            .destroy(|Path(id): Path<u64>| async move { format!("users#destroy id={id}") });

        let app = ApiRouter::new().merge(users);

        assert_eq!(call_route(&app, Method::GET, "/users").await, "users#index");

        assert_eq!(
            call_route(&app, Method::POST, "/users").await,
            "users#create"
        );

        assert_eq!(
            call_route(&app, Method::GET, "/users/new").await,
            "users#new"
        );

        assert_eq!(
            call_route(&app, Method::GET, "/users/1").await,
            "users#show id=1"
        );

        assert_eq!(
            call_route(&app, Method::GET, "/users/1/edit").await,
            "users#edit id=1"
        );

        assert_eq!(
            call_route(&app, Method::PATCH, "/users/1").await,
            "users#update id=1"
        );

        assert_eq!(
            call_route(&app, Method::PUT, "/users/1").await,
            "users#update id=1"
        );

        assert_eq!(
            call_route(&app, Method::DELETE, "/users/1").await,
            "users#destroy id=1"
        );
    }

    async fn call_route(app: &ApiRouter, method: Method, uri: &str) -> String {
        let res = app
            .clone()
            .call(
                Request::builder()
                    .method(method)
                    .uri(uri)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        let bytes = axum::body::to_bytes(res.into_body(), usize::MAX)
            .await
            .unwrap();
        String::from_utf8(bytes.to_vec()).unwrap()
    }
}
