struct User {
    active: bool,
    email: String,
    username: String,
    login_count: i32,
}

fn main() {
    let mut user1 = User {
        active: true,
        email: String::from("testuser1@gmail.com"),
        username: String::from("testuser1"),
        login_count: 1,
    };

    let mut user2 = User {
        email: String::from("testuser2@gmail.com"),
        username: String::from("testuser2"),
        ..user1
    };

    let user1_email = user1.email;
    let user2_email = user2.email;
    let user1_login_count = user1.login_count;
    let user2_login_count = user2.login_count;

    println!("User1 Email: {user1_email}");
    println!("User1 Login Count: {user1_login_count}");
    println!("User2 Email: {user2_email}");
    println!("User2 Login Count: {user2_login_count}");
}
