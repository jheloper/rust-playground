fn main() {
    let news_article = NewsArticle {
        headline: String::from("headline!"),
        location: String::from("New York"),
        author: String::from("Tom"),
        content: String::from("this is news article!"),
    };

    println!("news article summary is {}", news_article.summary());

    let tweet = Tweet {
        username: String::from("Peter"),
        content: String::from("this is tweet content!"),
        reply: false,
        retweet: false,
    };

    println!("tweet summary is {}", tweet.summary());

    let feed = Feed {
        username: String::from("John"),
        content: String::from("this is feed content!"),
    };

    println!("feed summary is {}", feed.summary());

    notify(&news_article);
    notify(&tweet);
    notify(&feed);

    notify_trait_bound(&news_article);
    notify_trait_bound(&tweet);
    notify_trait_bound(&feed);

    notify2(&news_article, &tweet);

    let feed2 = Feed {
        username: String::from("James"),
        content: String::from("this is feed2 content!"),
    };

    notify_trait_bound2(&feed, &feed2);

    notify3(&news_article);

    notify_trait_bound3(&news_article);
}

trait Summarizable {
    fn author_summary(&self) -> String;

    fn summary(&self) -> String {
        format!("(Read more from {}...)", self.author_summary())
    }
}

#[allow(dead_code)] // 학습용 예제: 필드를 일부만 사용
struct NewsArticle {
    pub headline: String,
    pub location: String,
    pub author: String,
    pub content: String,
}

impl Summarizable for NewsArticle {
    fn author_summary(&self) -> String {
        format!("by {}", self.author)
    }
}

#[allow(dead_code)] // 학습용 예제: 필드를 일부만 사용
struct Tweet {
    pub username: String,
    pub content: String,
    pub reply: bool,
    pub retweet: bool,
}

impl Summarizable for Tweet {
    fn author_summary(&self) -> String {
        format!("@{}", self.username)
    }
}

#[allow(dead_code)] // 학습용 예제: 필드를 일부만 사용
struct Feed {
    pub username: String,
    pub content: String,
}

impl Summarizable for Feed {
    fn author_summary(&self) -> String {
        format!("by {}", self.username)
    }
}

// std::fmt::Display 와 헷갈리지 않도록 다른 이름을 사용.
trait Displayable {
    fn display(&self) -> String;
}

impl Displayable for NewsArticle {
    fn display(&self) -> String {
        format!("content is: {}", self.content)
    }
}

fn notify(item: &impl Summarizable) {
    println!("Breaking news! {}", item.summary());
}

fn notify_trait_bound<T: Summarizable>(item: &T) {
    println!("(Trait bound)Breaking news! {}", item.summary());
}

fn notify2(item1: &impl Summarizable, item2: &impl Summarizable) {
    println!(
        "Item1 summary is: {}, Item2 summary is: {}",
        item1.summary(),
        item2.summary()
    );
}

fn notify_trait_bound2<T: Summarizable>(item1: &T, item2: &T) {
    println!(
        "(Trait bound)Item1 summary is: {}, Item2 summary is: {}",
        item1.summary(),
        item2.summary()
    );
}

fn notify3(item: &(impl Summarizable + Displayable)) {
    println!("Item is: {}, {}", item.summary(), item.display());
}

fn notify_trait_bound3<T: Summarizable + Displayable>(item: &T) {
    println!(
        "(Trait bound)Item is: {}, {}",
        item.summary(),
        item.display()
    );
}
