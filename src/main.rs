#[macro_use]
extern crate rocket;

use rocket::serde::json::Json;
use rocket::serde::Serialize;

#[derive(Serialize)]
#[serde(crate = "rocket::serde")]
struct Index {
    message: &'static str,
    endpoints: Vec<&'static str>,
}

#[derive(Serialize)]
#[serde(crate = "rocket::serde")]
struct Health {
    status: &'static str,
}

#[derive(Serialize)]
#[serde(crate = "rocket::serde")]
struct Greeting {
    greeting: String,
}

#[derive(Serialize)]
#[serde(crate = "rocket::serde")]
struct ApiError {
    error: &'static str,
}

#[get("/")]
fn index() -> Json<Index> {
    Json(Index {
        message: "Rocket on Railway",
        endpoints: vec!["GET /health", "GET /greet?name=world"],
    })
}

#[get("/health")]
fn health() -> Json<Health> {
    Json(Health { status: "ok" })
}

// `name` is optional in the signature so a missing parameter is a 400 with a
// readable body, rather than Rocket's default 422 with none.
#[get("/greet?<name>")]
fn greet(name: Option<&str>) -> Result<Json<Greeting>, (rocket::http::Status, Json<ApiError>)> {
    match name.map(str::trim).filter(|n| !n.is_empty()) {
        Some(n) => Ok(Json(Greeting {
            greeting: format!("Hello, {n}"),
        })),
        None => Err((
            rocket::http::Status::BadRequest,
            Json(ApiError {
                error: "name query parameter is required",
            }),
        )),
    }
}

#[launch]
fn rocket() -> _ {
    rocket::build().mount("/", routes![index, health, greet])
}
