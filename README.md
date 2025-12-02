# How to use

**1. Create a application in your auth0 tenant**

- Start by creating a application for you API in auth0 tenant.
- Toggle on the `Username-Password-Authentication` under the Conenctions tab in the application settings.
- Under the settings tab, scroll all the way down to advanced settings. Under the Grant Types tab, toggle on `Client Credentials` and `Password`

<br>

**2. Enable token issuing for applications**

- Under your tenant name in the left top corner, click on settings.
- Under the General tab, scroll down to API `Authorization Settings`, under `Default Directory` add: `Username-Password-Authentication`

<br>

**3. Add secrets into `.env` file**

- Visit the `.env.example` to see the structure
- Add client id and secret from your application in auth0
- Add your auth0 tenant domain and audience

<br>

**4. Run it**

Run the command and insert data when prompted.

```rust
cargo run
```
