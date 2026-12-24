# 26 · The Guild Board

One real program, built layer by layer in `exercises/lesson26/guildboard`.

```text
  guildboard                guildboard-server
      cli                        server
       |                           |
     client  ------ HTTP ------>  api
                                   |
                                 store
                                   |
                domain   (the rules, for everybody)
```

| Quest | File | Tools |
|---|---|---|
| 26-1 | `domain.rs`: the types and the rules | `serde`, `thiserror` |
| 26-2 | `store.rs`: keeps the quests in a database | `sqlx` |
| 26-3 | `api.rs`: answers requests | `axum` |
| 26-4 | `client.rs`: sends requests | `reqwest` |
| 26-5 | `cli.rs`: the command line tool | `clap`, `anyhow` |
| Boss | `server.rs`: starts and stops everything | `tokio`, `toml` |

## Why it is built like this

- **The rules are in one place.** All other layers only use them.
- **Every layer has its own errors.** `#[from]`, `IntoResponse` and `context` turn them into the errors of the next layer.
- **Client and server share their types.** If they don't fit anymore, the code doesn't compile.
- **`main.rs` is very short.** Everything that you want to test is in the library.
- **Database errors stay secret.** The user only reads "internal error".

## Go on from here

- Put `tracing` into the handlers.
- Let the client ask again on a 503.
- Use migrations for the tables.
- Split it into a workspace: rules, server, client.
