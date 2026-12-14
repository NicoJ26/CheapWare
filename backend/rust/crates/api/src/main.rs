//Axum: servidor HTTP y rutas.
//Tokio: ejecución asíncrona.
//Serde: recepción de JSON.
//Serde JSON: construcción de respuestas.e.

use axum::{Json, Router, http::StatusCode, routing::post};
use serde::Deserialize;
use serde_json::{Value, json};

use cheapware_core::{MatchDecision, SpecificationMatch, process_products};

#[derive(Deserialize)]
struct CompareRequest {
    first_product: String,
    second_product: String,
}

async fn compare_products(Json(payload): Json<CompareRequest>) -> (StatusCode, Json<Value>) {
    if payload.first_product.trim().is_empty() || payload.second_product.trim().is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({
                "error": "Los nombres de ambos productos son obligatorios"
            })),
        );
    }

    let result = process_products(&payload.first_product, &payload.second_product);

    let decision = match result.decision {
        MatchDecision::Candidate => "Candidate",
        MatchDecision::Rejected => "Rejected",
        MatchDecision::Review => "Review",
    };

    let specification_match = match result.specification_match {
        SpecificationMatch::Compatible => json!({
            "status": "Compatible",
            "differences": []
        }),
        SpecificationMatch::Incompatible(differences) => json!({
            "status": "Incompatible",
            "differences": differences
        }),
        SpecificationMatch::Indeterminate => json!({
            "status": "Indeterminate",
            "differences": []
        }),
    };

    (
        StatusCode::OK,
        Json(json!({
            "similarity": result.similarity,
            "decision": decision,
            "specification_match": specification_match
        })),
    )
}


///Funcion para comprobar si la API esta funcionando sin ejecutar una peticion
async fn health() -> Json<Value> {
    Json(json!({
        "status": "ok",
        "application": "CheapWare API",
        "version": "0.1.0"
    }))
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/health", axum::routing::get(health)) ///Verifica si esta funcionando
        .route("/api/products/compare", post(compare_products)); ///Ejecuta el motor de matching y devuelve un resultado

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .expect("No se pudo iniciar el servidor");

    println!("CheapWare API disponible en http://127.0.0.1:3000");

    axum::serve(listener, app)
        .await
        .expect("Error al ejecutar el servidor");
}
