use actix_web::{/*get, */post, web, App, HttpServer, Responder, HttpResponse};
use serde::Deserialize;
use sqlx::postgres::PgPoolOptions;
use actix_files as fs;
use actix_cors::Cors;

// Estructura para recibir los datos del JSON (Postman)
#[derive(Deserialize)]
struct RegistroRequest {
    email: String,
    password: String,
}

// Ruta de prueba para verificar que el servidor corre
/*#[get("/")]
async fn saludo() -> impl Responder {
    HttpResponse::Ok().body("¡Servidor Rust Actix funcionando correctamente!")
}*/

// Ruta para registrar usuarios en la base de datos
#[post("/registro")]
async fn registrar_usuario(
    info: web::Json<RegistroRequest>,
    db_pool: web::Data<sqlx::PgPool>
) -> impl Responder {
    println!("Intentando registrar a: {}", info.email);

    // Insertamos los datos en la tabla 'usuarios'
    let resultado = sqlx::query(
        "INSERT INTO usuarios (email, password) VALUES ($1, $2)"
    )
    .bind(&info.email)
    .bind(&info.password)
    .execute(db_pool.get_ref())
    .await;

    match resultado {
        Ok(_) => {
            println!("✅ Usuario guardado exitosamente: {}", info.email);
            HttpResponse::Ok().body(format!("Usuario {} guardado en DB", info.email))
        },
        Err(e) => {
            println!("❌ Error al insertar en DB: {}", e);
            HttpResponse::InternalServerError().body(format!("Error de base de datos: {}", e))
        }
    }
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    // Definimos la URL de conexión directamente para evitar errores de lectura del archivo .env
    let database_url = "postgres://postgres:04d10m04aEGR@localhost:5432/api_login".to_string();

    println!("Intentando conectar a PostgreSQL...");

    // Configuramos el pool de conexiones
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .expect("No se pudo conectar a la base de datos. Revisa que PostgreSQL esté encendido.");

    println!("✅ Conexión a la base de datos exitosa");
    println!("🚀 Servidor iniciado en http://127.0.0.1:8080");

    // Iniciamos el servidor web
HttpServer::new(move || {
    let cors = Cors::default()
        .allow_any_origin() // Permite solicitudes desde cualquier origen (útil para desarrollo)
        .allow_any_method() // Permite todos los métodos HTTP (GET, POST, etc.)
        .allow_any_header() // Permite cualquier encabezado
        .max_age(3600); // Cachea la respuesta de preflight por 1 hora
    App::new()
        .wrap(cors)
        .app_data(web::Data::new(pool.clone()))
        /*.service(saludo)*/
        .service(registrar_usuario)
        // Esta línea sirve los archivos de la carpeta 'static'
        .service(fs::Files::new("/static", "./static").show_files_listing())
        // Esta hace que al entrar a la raíz se vea el index.html
        .route("/", web::get().to (|| async {
            fs::NamedFile::open("./static/index.html")
        }))
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await
}