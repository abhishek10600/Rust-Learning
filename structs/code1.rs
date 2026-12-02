struct User {
    active: bool,
    email: String,
    username: String,
    login_count: u32,
}

fn main() {
    let mut user1 = User {
        active: true,
        email: String::from("testuser1@gmail.com"),
        username: String::from("testuser1"),
        login_count: 1,
    };

    let user1_email = user1.email;

    println!("User1 email: {user1_email}");

    let mut user2 = create_user(
        String::from("testuser2@gmail.com"),
        String::from("testuser2"),
    );

    let user2_username = user2.username;

    println!("User2 username: {user2_username}");
}

fn create_user(email: String, username: String) -> User {
    User {
        active: true,
        email: email,
        username: username,
        login_count: 1,
    }
}
