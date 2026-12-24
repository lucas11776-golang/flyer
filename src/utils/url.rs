


// TODO: clean it and rename according...
pub fn clean(path: impl Into<String>) -> Vec<String> {
    path
        .into()
        .trim_matches('/')
        .split("/")
        .map(|s| String::from(s))
        .filter(|v| v.ne(""))
        .collect::<Vec<String>>()
}

// pub fn clean(path: impl Into<String>) -> Vec<String> {
//     return path
//         .into()
//         .trim_matches('/')
//         .split("/")
//         .map(|s| String::from(s))
//         .filter(|v| v.ne(""))
//         .collect::<Vec<String>>();
// }