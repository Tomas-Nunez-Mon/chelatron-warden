import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";

type Mode = "select" | "personal" | "company";

interface ServerHealthResponse {
  status: string;
  version: string;
  initialized: boolean;
  smtp_configured: boolean;
}

const DOCKER_SNIPPET = `cd docker
cp .env.example .env
# Edita .env con VAULT_MASTER_KEY, JWT_SECRET y SMTP
docker compose up -d --build`;

export default function App() {
  const [mode, setMode] = useState<Mode>("select");
  const [step, setStep] = useState<number>(1);
  const [serverUrl, setServerUrl] = useState("http://localhost:8080");
  const [health, setHealth] = useState<ServerHealthResponse | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [checking, setChecking] = useState(false);

  async function testServerConnection() {
    setChecking(true);
    setError(null);
    setHealth(null);
    try {
      const res = await invoke<ServerHealthResponse>("check_company_server", {
        serverUrl,
      });
      setHealth(res);
    } catch (e) {
      setError(String(e));
    } finally {
      setChecking(false);
    }
  }

  return (
    <main className="container">
      <header className="header">
        <h1>Chelatron Warden</h1>
        <p className="muted">
          Gestor de contraseñas versionadas para uso personal local o servidor Docker empresarial.
        </p>
      </header>

      {mode === "select" && (
        <section className="grid">
          <div className="card">
            <h2>Modo Personal (Local)</h2>
            <p className="muted">
              Tus contraseñas se guardan únicamente en este equipo (SQLite cifrado con tu contraseña
              maestra). No requiere servidor ni internet.
            </p>
            <button className="btn" onClick={() => setMode("personal")}>
              Configurar bóveda local
            </button>
          </div>

          <div className="card">
            <h2>Modo Empresa (Docker)</h2>
            <p className="muted">
              Conecta la app al servidor Docker de tu empresa para usar una bóveda compartida con
              roles (Dueño, TI y Trabajador) y recuperación por correo.
            </p>
            <button
              className="btn"
              onClick={() => {
                setMode("company");
                setStep(1);
              }}
            >
              Iniciar asistente de empresa
            </button>
          </div>
        </section>
      )}

      {mode === "personal" && (
        <section className="card">
          <h2>Configuración de Bóveda Personal</h2>
          <p className="muted">
            En la Fase 2 aquí crearás tu contraseña maestra local, obtendrás tu Recovery Key y
            accederás a tu bóveda SQLite con historial de contraseñas.
          </p>
          <button className="btn btn-secondary" onClick={() => setMode("select")}>
            Volver al selector de modo
          </button>
        </section>
      )}

      {mode === "company" && (
        <section className="card">
          <div className="steps">
            <span className={`step-pill ${step === 1 ? "active" : ""}`}>1. Servidor Docker</span>
            <span className={`step-pill ${step === 2 ? "active" : ""}`}>2. Probar conexión</span>
            <span className={`step-pill ${step === 3 ? "active" : ""}`}>3. Usuario / Login</span>
            <span className={`step-pill ${step === 4 ? "active" : ""}`}>4. Seguridad local</span>
          </div>

          {step === 1 && (
            <div>
              <h3>Paso 1: Levantar el servidor de tu empresa</h3>
              <p className="muted">
                Si TI ya levantó el contenedor Docker, puedes saltar al Paso 2. Si estás instalando
                el servidor por primera vez, ejecuta estos comandos en el servidor:
              </p>
              <pre className="code-block">{DOCKER_SNIPPET}</pre>
              <div className="row" style={{ marginTop: "1rem" }}>
                <button className="btn btn-secondary" onClick={() => setMode("select")}>
                  Volver
                </button>
                <button className="btn" onClick={() => setStep(2)}>
                  Siguiente: Conectar al servidor
                </button>
              </div>
            </div>
          )}

          {step === 2 && (
            <div>
              <h3>Paso 2: Conectar con el servidor Docker</h3>
              <label htmlFor="server-url">URL del servidor de la empresa</label>
              <input
                id="server-url"
                className="input"
                value={serverUrl}
                onChange={(e) => setServerUrl(e.target.value)}
                placeholder="https://vault.miempresa.com"
              />
              <div className="row">
                <button className="btn" onClick={testServerConnection} disabled={checking}>
                  {checking ? "Probando..." : "Probar conexión"}
                </button>
                <button className="btn btn-secondary" onClick={() => setStep(1)}>
                  Atrás
                </button>
                <button
                  className="btn"
                  disabled={!health}
                  onClick={() => setStep(3)}
                >
                  Continuar
                </button>
              </div>

              {health && (
                <p className="status-ok" style={{ marginTop: "1rem" }}>
                  Conexión exitosa (v{health.version}) — Estado:{" "}
                  {health.initialized
                    ? "Servidor inicializado (listo para iniciar sesión)"
                    : "Servidor nuevo (crear cuenta Dueño inicial)"}
                  {" · "}SMTP: {health.smtp_configured ? "Configurado" : "Sin configurar"}
                </p>
              )}
              {error && (
                <p className="status-err" style={{ marginTop: "1rem" }}>
                  No se pudo conectar: {error}
                </p>
              )}
            </div>
          )}

          {step === 3 && (
            <div>
              <h3>
                Paso 3:{" "}
                {health?.initialized
                  ? "Iniciar sesión en la empresa"
                  : "Crear primer usuario (Dueño)"}
              </h3>
              <p className="muted">
                {health?.initialized
                  ? "Ingresa con tu correo y contraseña corporativos (con opción de recuperación por código al correo)."
                  : "Como este servidor aún no tiene usuarios, el primer registro tendrá rol Dueño y podrá crear cuentas de TI y Trabajadores."}
              </p>
              <div className="row">
                <button className="btn btn-secondary" onClick={() => setStep(2)}>
                  Atrás
                </button>
                <button className="btn" onClick={() => setStep(4)}>
                  Siguiente: Preferencias locales
                </button>
              </div>
            </div>
          )}

          {step === 4 && (
            <div>
              <h3>Paso 4: Preferencias de seguridad locales</h3>
              <p className="muted">
                Aquí configurarás el tiempo de auto-bloqueo por inactividad y la limpieza automática
                del portapapeles al copiar contraseñas.
              </p>
              <div className="row">
                <button className="btn btn-secondary" onClick={() => setStep(3)}>
                  Atrás
                </button>
                <button className="btn" onClick={() => setMode("select")}>
                  Finalizar vista previa
                </button>
              </div>
            </div>
          )}
        </section>
      )}
    </main>
  );
}
