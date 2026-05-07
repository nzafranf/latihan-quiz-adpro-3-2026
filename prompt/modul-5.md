```markdown
# Tutorial & Group Project Progress

[cite_start]In this tutorial, you will be working on 2 (two) projects[cite: 347]. [cite_start]You will implement a notification system that sends notification from a Publisher web app to one or more Receiver/Subscriber web app(s)[cite: 348]. [cite_start]You will be using Rust in this tutorial, with Rocket as the web framework[cite: 349]. [cite_start]For the tutorial, as usual, the checkpoints are marked with red font colour[cite: 350].

## Prerequisites

[cite_start]Before starting the development process, please install the following environments: [cite: 352]
1.  **Rust**. [cite_start]If you have not installed Rust, visit [https://rustup.rs/](https://rustup.rs/) to get installer executable for Rust[cite: 353].
2.  [cite_start]**Git**[cite: 354].
3.  [cite_start]**Visual Studio Code** with rust-analyzer extension[cite: 355].
4.  [cite_start]**Postman** to help you test your works[cite: 355].

## Tutorial Preparation

1.  [cite_start]Clone [https://gitlab.com/ichlaffterlalu/bambangshop](https://gitlab.com/ichlaffterlalu/bambangshop) to a new Git repository[cite: 357]. [cite_start]Do not forget to change the origin remote URL by executing `git remote set-url origin [new_repo_link]` command[cite: 357]. [cite_start]This repository contains the publisher (or main) application[cite: 358].
2.  [cite_start]Clone [https://gitlab.com/ichlaffterlalu/bambangshop-receiver](https://gitlab.com/ichlaffterlalu/bambangshop-receiver) to a new Git repository[cite: 359]. [cite_start]Do not forget to change the origin remote URL by executing `git remote set-url origin [new_repo_link]` command[cite: 359]. [cite_start]This repository contains the subscriber (or receiver) application[cite: 360].
3.  [cite_start]Download this Postman collection to help you test your works: [https://ristek.link/AdvProgWeek7Postman](https://ristek.link/AdvProgWeek7Postman)[cite: 361, 362].
4.  [cite_start]Import the Postman collection to your Postman workspace, by using the "Import" button on the right side of your workspace's title[cite: 363]. [cite_start]If you successfully import the collection, these endpoints will show up in your workspace[cite: 364]:
    * [cite_start]**BambangShop Publisher** [cite: 371]
        * [cite_start]Product [cite: 373]
        * [cite_start]Notification [cite: 376]
    * [cite_start]**BambangShop Receiver** [cite: 379]
5.  [cite_start]In the main application, there is a feature already implemented: Products[cite: 381]. [cite_start]To check the Product feature, you can run the app using `cargo run`[cite: 382].
6.  [cite_start]The main application by default listens to localhost (127.0.0.1) port 8000[cite: 383].
7.  [cite_start]The receiver application by default listens to localhost (127.0.0.1) port 8001, but you can change it by editing the `ROCKET_PORT` environment variable[cite: 384].
8.  [cite_start]For both main and receiver apps, you can edit/create environment variables using the `.env` file, placed in each project's root folder[cite: 385].
9.  [cite_start]Please read `README.md` of each project before you continue doing this tutorial[cite: 387].

---

## The Problem We Need to Solve

[cite_start]The current condition of Bambang Shop app can create a new Product, list all Products available in the shop, get a Product by ID, and delete a Product by ID[cite: 389]. [cite_start]Pak Bambang wants to expand the exposure of his products sold in BambangShop[cite: 390]. [cite_start]This is why Pak Bambang asks you to implement a Notification system[cite: 391].

[cite_start]To use the notification system, BambangShop will provide a receiver app that can be used by users to subscribe to one or more product types available[cite: 392]. [cite_start]Users can also unsubscribe from a product type[cite: 393]. If a user subscribed to a product type, he/she will be notified when:
* [cite_start]There is a new Product with the same product type, or [cite: 394]
* [cite_start]A Product with the same product type is deleted from the store, or [cite: 395]
* [cite_start]BambangShop promotes a Product with the same product type[cite: 395].

[cite_start]We will solve this problem by using the **Observer pattern**[cite: 396]. [cite_start]The main app will retain lists of Subscribers that follow a product type[cite: 397]. [cite_start]Then, when one of the events happens, the main app will execute `notify()` to make HTTP requests to every Subscriber that subscribed to the relevant product type[cite: 398]. [cite_start]The request will contain data for the notification of that current event[cite: 399]. [cite_start]These HTTP requests are directed towards the `/receive` URL of the Receiver app[cite: 400].


---

## The Main App (Part 1): Models and Repository

### To-Do Checklist

1.  [cite_start]Create a new file `src/model/subscriber.rs`, then make a `Subscriber` model struct[cite: 404].

```rust
use rocket::serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(crate = "rocket::serde")]
pub struct Subscriber {
    pub url: String,
    pub name: String,
}
```
[cite_start][cite: 406, 419, 421, 423-429]

2.  [cite_start]Edit `src/model/mod.rs`, add this line to recognize subscriber as a submodule[cite: 430].
    [cite_start]`pub mod subscriber;` [cite: 432]
3.  [cite_start]**[Commit]** your changes to Git with the message: "Create Subscriber model struct." [cite: 433]
4.  [cite_start]Create a new file `src/model/notification.rs`, then make `Notification` model struct[cite: 434].

```rust
use rocket::serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(crate = "rocket::serde")]
pub struct Notification {
    pub product_title: String,
    pub product_type: String,
    pub product_url: String,
    pub subscriber_name: String,
    pub status: String
}
```
[cite_start][cite: 437, 439, 441, 443-455]

5.  [cite_start]Edit `src/model/mod.rs`, add this line to recognize notification as a submodule[cite: 456].
    [cite_start]`pub mod notification;` [cite: 456]
6.  [cite_start]**[Commit]** your changes to Git with the message: "Create Notification model struct." [cite: 457]
7.  [cite_start]Create a new file `src/repository/subscriber.rs`, then make the `SUBSCRIBERS` "lazy static" variable[cite: 458].

```rust
use dashmap::DashMap;
use lazy_static::lazy_static;
use crate::model::subscriber::Subscriber;

// Singleton of Database
lazy_static! {
    static ref SUBSCRIBERS: DashMap<String, DashMap<String, Subscriber>> = DashMap::new();
}
```
[cite_start][cite: 461, 463, 465, 467, 469-471]

8.  [cite_start]Make `SubscriberRepository` struct skeleton in `src/repository/subscriber.rs`[cite: 475].

```rust
pub struct SubscriberRepository;

impl SubscriberRepository {
}
```
[cite_start][cite: 477, 481]

9.  [cite_start]Edit `src/repository/mod.rs`, add this line to recognize subscriber as a submodule[cite: 482].
    [cite_start]`pub mod subscriber;` [cite: 483]
10. [cite_start]**[Commit]** your changes to Git with the message: "Create Subscriber database and Subscriber repository struct skeleton." [cite: 484]
11. [cite_start]Implement `add` function in `SubscriberRepository`[cite: 486].

```rust
pub fn add(product_type: &str, subscriber: Subscriber) -> Subscriber {
    let subscriber_value = subscriber.clone();
    if SUBSCRIBERS.get(product_type).is_none() {
        SUBSCRIBERS.insert(String::from(product_type), DashMap::new());
    }
    SUBSCRIBERS.get(product_type).unwrap()
        .insert(subscriber_value.url.clone(), subscriber_value);
    return subscriber;
}
```
[cite_start][cite: 497-503]

12. [cite_start]**[Commit]** your changes to Git with the message: "Implement add function in Subscriber repository." [cite: 504]
13. [cite_start]Implement `list_all` function in `SubscriberRepository`[cite: 506].

```rust
pub fn list_all(product_type: &str) -> Vec<Subscriber> {
    if SUBSCRIBERS.get(product_type).is_none() {
        SUBSCRIBERS.insert(String::from(product_type), DashMap::new());
    }
    return SUBSCRIBERS.get(product_type).unwrap().iter()
        .map(|f| f.value().clone()).collect();
}
```
[cite_start][cite: 515-519]

14. [cite_start]**[Commit]** your changes to Git with the message: "Implement list_all function in Subscriber repository." [cite: 520]
15. [cite_start]Implement `delete` function in `SubscriberRepository`[cite: 521].

```rust
pub fn delete(product_type: &str, url: &str) -> Option<Subscriber> {
    if SUBSCRIBERS.get(product_type).is_none() {
        return None;
    }
    let result = SUBSCRIBERS.get(product_type).unwrap()
        .remove(url);
    if !result.is_none() {
        return Some(result.unwrap().1);
    }
    return None;
}
```
[cite_start][cite: 522, 526, 531, 533, 535, 537, 542]

16. [cite_start]**[Commit]** your changes to Git with the message: "Implement delete function in Subscriber repository." [cite: 543]
17. [cite_start]Write your answer to **Reflection Publisher-1** below in `README.md` of the main project, then commit it[cite: 544].
18. [cite_start]Push your commits to your Git repository[cite: 546].

---

## Reflection Publisher-1

1.  [cite_start]In the Observer pattern diagram explained by the Head First Design Pattern book, Subscriber is defined as an interface[cite: 549]. [cite_start]Explain based on your understanding of Observer design patterns, do we still need an interface (or trait in Rust) in this BambangShop case, or a single Model struct is enough? [cite: 550]
2.  [cite_start]`id` in Program and `url` in Subscriber is intended to be unique[cite: 551]. [cite_start]Explain based on your understanding, is using `Vec` (list) sufficient or using `DashMap` (map/dictionary) like we currently use is necessary for this case? [cite: 552]
3.  [cite_start]When programming using Rust, we are enforced by rigorous compiler constraints to make a thread-safe program[cite: 553]. [cite_start]In the case of the List of Subscribers (`SUBSCRIBERS`) static variable, we used the `DashMap` external library for thread safe `HashMap`[cite: 554]. [cite_start]Explain based on your understanding of design patterns, do we still need `DashMap` or we can implement Singleton pattern instead? [cite: 555]

---

## The Main App (Part 2): Service and Controller/Handler

### To-Do Checklist

1.  [cite_start]Create a new file `src/service/notification.rs`, then make `NotificationService` struct skeleton[cite: 560].

```rust
pub struct NotificationService;

impl NotificationService {
}
```
[cite_start][cite: 578, 581]

2.  [cite_start]Edit `src/service/mod.rs`, add this line to recognize notification as a submodule[cite: 583].
    [cite_start]`pub mod notification;` [cite: 583]
3.  [cite_start]Create new file `src/controller/notification.rs`, then insert dependencies[cite: 585].
4.  [cite_start]Edit `src/controller/mod.rs`, add this line to recognize notification as a submodule[cite: 597].
    [cite_start]`pub mod notification;` [cite: 597]
5.  [cite_start]Edit `src/controller/mod.rs`, modify `route_stage` function to add methods in submodule notification to be mapped to `/notification`[cite: 598, 599].
6.  [cite_start]**[Commit]** your changes to Git with the message: "Create Notification service struct skeleton." [cite: 609]
7.  [cite_start]Add `subscribe` function to `NotificationService` struct in `src/service/notification.rs`[cite: 611].

```rust
pub fn subscribe (product_type: &str, subscriber: Subscriber) -> Result<Subscriber> {
    let product_type_upper: String = product_type.to_uppercase();
    let product_type_str: &str = product_type_upper.as_str();
    let subscriber_result: Subscriber = SubscriberRepository::add(product_type_str, subscriber);
    return Ok(subscriber_result);
}
```
[cite_start][cite: 612, 614, 616, 618, 619, 621]

8.  [cite_start]**[Commit]** your changes to Git with the message: "Implement subscribe function in Notification service." [cite: 623]
9.  [cite_start]Implement `subscribe` function in `src/controller/notification.rs`[cite: 625].

```rust
#[post("/subscribe/<product_type>", data = "<subscriber>")]
pub fn subscribe(product_type: &str, subscriber: Json<Subscriber>) -> Result<Created<Json<Subscriber>>> {
    return match NotificationService::subscribe(product_type, subscriber.into_inner()) {
        Ok(f) => Ok(Created::new("/").body(Json::from(f))),
        Err(e) => Err(e)
    };
}
```
[cite_start][cite: 626, 627, 629, 638, 639]

10. [cite_start]Add `subscribe` handler function in `route_stage` function in `src/controller/mod.rs`[cite: 640].
11. [cite_start]**[Commit]** your changes to Git with the message: "Implement subscribe function in Notification controller." [cite: 650]
12. [cite_start]Add the `unsubscribe` function to `NotificationService` struct in `src/service/notification.rs` [cite: 652-655].

```rust
pub fn unsubscribe (product_type: &str, url: &str) -> Result<Subscriber> {
    let product_type_upper: String = product_type.to_uppercase();
    let product_type_str: &str = product_type_upper.as_str();
    let result: Option<Subscriber> = SubscriberRepository::delete(product_type_str, url);
    if result.is_none() {
        return Err(compose_error_response(
            Status::NotFound,
            String::from("Subscriber not found.")
        ));
    }
    return Ok(result.unwrap());
}
```
[cite_start][cite: 662-666, 668, 670, 676]

13. [cite_start]**[Commit]** your changes to Git with the message: "Implement unsubscribe function in Notification service." [cite: 678]
14. [cite_start]Implement `unsubscribe` handler function in `src/controller/notification.rs`[cite: 679].

```rust
#[post("/unsubscribe/<product_type>?<url>")]
pub fn unsubscribe (product_type: &str, url: &str) -> Result<Json<Subscriber>> {
    return match NotificationService::unsubscribe(product_type, url) {
        Ok(f) => Ok(Json::from(f)),
        Err(e) => Err(e)
    };
}
```
[cite_start][cite: 681, 683, 687-689]

15. [cite_start]Add `unsubscribe` handler function in `route_stage` function in `src/controller/mod.rs`[cite: 694].
16. [cite_start]**[Commit]** your changes to Git with the message: "Implement unsubscribe function in Notification controller." [cite: 709]
17. [cite_start]Write your answer to **Reflection Publisher-2** below in `README.md` of the main project, then commit it[cite: 710].
18. [cite_start]Push your commits to your Git repository[cite: 711].
19. [cite_start]At this point, you can try your new methods by executing `cargo run`[cite: 712].
20. [cite_start]You can use the provided Postman collection to interact with the app using HTTP requests[cite: 713]. [cite_start]Example subscription: `POST http://localhost:8000/notification/subscribe/APPLIANCES` [cite: 714-718].

---

## Reflection Publisher-2

1.  [cite_start]In the Model-View Controller (MVC) compound pattern, there is no "Service" and "Repository"[cite: 744]. [cite_start]Model in MVC covers both data storage and business logic[cite: 745]. [cite_start]Explain based on your understanding of design principles, why we need to separate "Service" and "Repository" from a Model? [cite: 746]
2.  What happens if we only use the Model? [cite_start]Explain your imagination on how the interactions between each model (Program, Subscriber, Notification) affect the code complexity for each model? [cite: 747]
3.  Have you explored more about Postman? [cite_start]Tell us how this tool helps you to test your current work[cite: 748].

---

## The Main App (Part 3): Subscriber's Update Logic

### To-Do Checklist

1.  [cite_start]Implement `update` method in `Subscriber` model in `src/model/subscriber.rs`[cite: 754]. [cite_start]This method will send a notification to a Subscriber based on the provided URL, using HTTP POST request[cite: 754].

```rust
impl Subscriber {
    #[tokio::main]
    pub async fn update(&self, payload: Notification) {
        REQWEST_CLIENT
            .post(&self.url)
            .header("Content-Type", "application/json")
            .body(to_string(&payload).unwrap())
            .send().await.ok();
        log::warn!("Sent {} notification of: [{}] {}, to: {}",
            payload.status, payload.product_type, payload.product_title, self.url);
    }
}
```
[cite_start][cite: 756-759, 761, 775, 776-777]

2.  [cite_start]**[Commit]** your changes to Git with the message: "Implement update method in Subscriber model to send notification HTTP requests." [cite: 778]
3.  [cite_start]Implement `notify` function in `NotificationService` in `src/service/notification.rs`[cite: 779]. [cite_start]This method will prepare notification payload and then make threads to call `update()` method for each subscriber[cite: 779].

```rust
pub fn notify(&self, product_type: &str, status: &str, product: Product) {
    let mut payload = Notification {
        product_title: product.clone().title,
        product_type: String::from(product_type),
        product_url: product.clone().get_url(),
        subscriber_name: String::from(""),
        status: String::from(status)
    };
    let subscribers: Vec<Subscriber> = SubscriberRepository::list_all(product_type);
    for subscriber in subscribers {
        payload.subscriber_name = subscriber.clone().name;
        let subscriber_clone = subscriber.clone();
        let payload_clone = payload.clone();
        thread::spawn(move || subscriber_clone.update(payload_clone));
    }
}
```
[cite_start][cite: 780, 799, 801-807, 808-810]

4.  [cite_start]**[Commit]** your changes to Git with the message: "Implement notify function in Notification service to notify each Subscriber." [cite: 811]
5.  [cite_start]Implement `publish` function in `ProductService` in `src/service/product`[cite: 813].

```rust
pub fn publish(id: usize) -> Result<Product> {
    let product_opt: Option<Product> = ProductRepository::get_by_id(id);
    if product_opt.is_none() {
        return Err(compose_error_response(
            Status::NotFound,
            String::from("Product not found.")
        ));
    }
    let product = product_opt.unwrap();
    NotificationService.notify(&product.product_type, "PROMOTION", product.clone());
    return Ok(product);
}
```
[cite_start][cite: 815-820, 836-837]

6.  [cite_start]Implement `publish` handler function in `src/controller/product`[cite: 838].
7.  [cite_start]Add `publish` handler function in `route_stage` function in `src/controller/mod.rs` to map it to `/product`[cite: 852, 853].
8.  [cite_start]**[Commit]** changes to Git with this message: "Implement publish function in Program service and Program controller." [cite: 864]
9.  [cite_start]Import `NotificationService` to `src/service/product.rs`[cite: 865, 866].
10. [cite_start]Add `NotificationService.notify` call to `create` function in `ProductService`[cite: 867, 868].

```rust
pub fn create(mut product: Product) -> Result<Product> {
    product.product_type = product.product_type.to_uppercase();
    let product_result = ProductRepository::add(product);
    NotificationService.notify(&product_result.product_type, "CREATED", product_result.clone());
    return Ok(product_result);
}
```
[cite_start][cite: 877-883]

11. [cite_start]Add `NotificationService.notify` call to `delete` method in `ProductService`[cite: 884].
12. [cite_start]**[Commit]** the changes to Git with this message: "Edit Product service methods to call notify after create/delete." [cite: 913]
13. [cite_start]Push your commits to your Git repository[cite: 963].

---

## Reflection Publisher-3

1.  [cite_start]Observer Pattern has two variations: **Push model** (publisher pushes data to subscribers) and **Pull model** (subscribers pull data from publisher)[cite: 966]. [cite_start]In this tutorial case, which variation are we using? [cite: 967]
2.  [cite_start]What are the advantages and disadvantages of using the other variation? [cite: 968]
3.  [cite_start]Explain what will happen to the program if we decide to not use multi-threading in the notification process[cite: 970].

---

## The Receiver App (Part 1): Models and Repository

### To-Do Checklist

1.  [cite_start]Create file `src/model/subscriber.rs`, make `SubscriberRequest` model struct[cite: 975].
2.  [cite_start]Edit `src/model/mod.rs`, add `pub mod subscriber;`[cite: 991, 992].
3.  [cite_start]**[Commit]**: "Create Subscriber Request model struct." [cite: 993]
4.  [cite_start]Create file `src/model/notification.rs`, make `Notification` model struct implementing `Display` trait[cite: 994, 995].

```rust
impl Display for Notification {
    fn fmt(&self, f: &mut Formatter<_>) -> Result {
        if self.status.to_uppercase().eq("CREATED") {
            return write!(f, "Hello {}, let's try our new {} product: {}, only in BambangShop! Check it out: {}",
                self.subscriber_name, self.product_type.to_lowercase(), self.product_title, self.product_url);
        } else if self.status.to_uppercase().eq("DELETED") {
            return write!(f, "Hello {}, we informed that our {} product called {} already sold out...",
                self.subscriber_name, self.product_type.to_lowercase(), self.product_title);
        } else {
            return write!(f, "Hello {}, let's try our {} product: {}, grab it out before the stock ran out! Check it out: {}",
                self.subscriber_name, self.product_type.to_lowercase(), self.product_title, self.product_url);
        }
    }
}
```
[cite_start][cite: 1022, 1036-1045]

5.  [cite_start]Edit `src/model/mod.rs`, add `pub mod notification;`[cite: 1050, 1052].
6.  [cite_start]**[Commit]**: "Create Notification model struct." [cite: 1054]
7.  [cite_start]Create file `src/repository/notification.rs`, make `NOTIFICATIONS` lazy static `RwLock<Vec<Notification>>`[cite: 1055, 1071].
8.  [cite_start]Make `NotificationRepository` struct skeleton[cite: 1074].
9.  [cite_start]Edit `src/repository/mod.rs`, add `pub mod notification;`[cite: 1081, 1082].
10. [cite_start]**[Commit]**: "Create Notification database and Notification repository struct skeleton." [cite: 1083]
11. [cite_start]Implement `add` and `list_all_as_string` functions in `NotificationRepository`[cite: 1084, 1096].

```rust
pub fn add(notification: Notification) -> Notification {
    NOTIFICATIONS.write().unwrap().push(notification.clone());
    return notification;
}

pub fn list_all_as_string() -> Vec<String> {
    return NOTIFICATIONS.read().unwrap().iter().map(|f| format!("{}", f.clone())).collect();
}
```
[cite_start][cite: 1090-1093, 1100-1102]

12. [cite_start]**[Commit]**: "Implement list_all_as_string function in Subscriber repository." [cite: 1103]
13. [cite_start]Write **Reflection Subscriber-1** and push[cite: 1104, 1105].

---

## Reflection Subscriber-1

1.  [cite_start]In this tutorial, we used `RwLock<>` to synchronise the use of `Vec` of Notifications[cite: 1109]. [cite_start]Explain why it is necessary, and why we do not use `Mutex<>` instead? [cite: 1110]
2.  [cite_start]Compared to Java where we can mutate the content of a static variable via a static function, why did not Rust allow us to do so? [cite: 1112]

---

## The Receiver App (Part 2): Service and Controller/Handler

### To-Do Checklist

1.  [cite_start]Create `NotificationService` skeleton in `src/service/notification.rs`[cite: 1117].
2.  [cite_start]Create `notification.rs` controller and update submodules[cite: 1148, 1160].
3.  [cite_start]**[Commit]**: "Create Notification service struct skeleton." [cite: 1161]
4.  [cite_start]Add `subscribe_request` private async function to `NotificationService`[cite: 1162].

```rust
#[tokio::main]
async fn subscribe_request(product_type: String) -> Result<SubscriberRequest> {
    let product_type_upper: String = product_type.to_uppercase();
    let notification_receiver_url: String = format!("{}/receive", APP_CONFIG.get_instance_root_url());
    let payload = SubscriberRequest {
        name: APP_CONFIG.get_instance_name().to_string(),
        url: notification_receiver_url
    };
    let request_url = format!("{}/notification/subscribe/{}", APP_CONFIG.get_publisher_root_url(), product_type_upper);
    let request = REQWEST_CLIENT.post(request_url.clone())
        .header("Content-Type", "application/json")
        .body(to_string(&payload).unwrap())
        .send().await;
    // ... handle response ...
}
```
[cite_start][cite: 1165-1179, 1224]

5.  [cite_start]Implement `subscribe`, `unsubscribe`, `receive_notification`, and `list_messages` in `NotificationService` and their corresponding handlers in the controller[cite: 1228, 1240, 1327, 1346, 1374, 1382, 1409, 1417].
6.  [cite_start]Mount routes in `src/controller/mod.rs`[cite: 1406, 1440].
7.  [cite_start]**[Commit]** all changes as requested[cite: 1441].
8.  [cite_start]Create three different instances of Receiver app (port 8001, 8002, 8003) and test using Postman[cite: 1443, 1455].

---

## Reflection Subscriber-2

1.  [cite_start]Have you explored things outside of the steps, for example: `src/lib.rs`? [cite: 1512]
2.  [cite_start]How does the Observer pattern ease you to plug in more subscribers? [cite: 1514] [cite_start]How about spawning more than one instance of Main app? [cite: 1515]
3.  [cite_start]Have you tried making your own Tests or enhancing Postman documentation? [cite: 1516]

---

## Grading Scheme

| Component | Scale |
| :--- | :--- |
| **Commits (Tutorial)** | [cite_start]80% [cite: 1524] |
| **Reflections** | [cite_start]20% (4% each, 5 total) [cite: 1525] |

**Rubrics:**
* **Commits**: 100% correct = Score 4; >=75% = Score 3; >[cite_start]=50% = Score 2[cite: 1527].
* [cite_start]**Reflections**: Sound description and comprehensive analysis = Score 4[cite: 1527].