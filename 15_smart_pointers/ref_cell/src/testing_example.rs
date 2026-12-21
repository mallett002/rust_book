// 1. Trait - contract of what should do
pub trait SpotifyClient {
    fn get_username(&self) -> String;
}

// 2. Real implementation of the trait
pub struct RealSpotifyClient;

impl SpotifyClient for RealSpotifyClient {
    fn get_username(&self) -> String {
        // Pretend this came from Spotify
        "spotify_user_123".to_string()
    }
}

// 3. Service that accepts the dependency (something that is the trait)
// Notice: inject a client when creating user service (UserService doesn't create its own client)
pub struct UserService<T: SpotifyClient> {
    client: T,
}

impl<T: SpotifyClient> UserService<T> {
    pub fn new(client: T) -> Self {
        Self { client }
    }

    pub fn get_user(&self) -> String {
        self.client.get_username()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    // setup - use fake client to pass to service (mock) or (fake trait)

    struct FakeClient {
        get_user_calls: RefCell<u8>,
    }

    impl SpotifyClient for FakeClient {
        fn get_username(&self) -> String {
            *self.get_user_calls.borrow_mut() += 1;

            "fake_user".to_string()
        }
    }

    #[test]
    fn gets_username() {
        let fake_client = FakeClient {get_user_calls: RefCell::new(0)};
        let service = UserService::new(fake_client);

        let user = service.get_user();

        assert_eq!(user, String::from("fake_user"));

        assert_eq!(*service.client.get_user_calls.borrow(), 1);
    }
}
