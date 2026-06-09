//! A simple rust library to display text on multiple lines without cutting words.
use textwrap::wrap;
/// Gets the terminal width and display the text on multiple lines without cutting words.
///
/// # Arguments
/// string - The text that will be splitted to fit to the terminal width. It can be from the following types : &str, String, &String,Box<str>, Cow<'_, str> or any personalized type implementing AsRef<str>.
///
/// # Returns
/// No value returned : the result is directly printed in the console.
///
/// # Examples
/// ```no_run
/// // Importing the suprint function from the suprint_rs library.
/// use suprint_rs::suprint;
/// // The text variable store a long text.
/// let text = "Lorem ipsum dolor sit amet, consectetur adipiscing elit. Maecenas sit amet arcu est. Etiam posuere arcu quis fermentum imperdiet. In malesuada, dolor id aliquam eleifend, orci ipsum mattis sem, quis mollis velit nibh sit amet metus. Nulla condimentum eros vitae purus cursus, vel rutrum massa porta. Pellentesque in suscipit nibh. Pellentesque habitant morbi tristique senectus et netus et malesuada fames ac turpis egestas. Praesent id ipsum sem. Donec sem odio, mattis ut porta at, cursus non ex. Nulla facilisi. Nunc nec sem eget orci bibendum varius. Vivamus nec aliquam metus. Integer ac nunc mollis, faucibus mauris efficitur, blandit nisi. Nam tincidunt lectus at sapien ultrices imperdiet. Vestibulum vestibulum, neque a ultricies vestibulum, felis augue porta ipsum, non tristique ipsum ante a magna.";
/// // Expected result : the text has to be printed without words being cut on a terminal window.
/// suprint(format!("{}", text));
/// ```
///
/// # Dependencies
/// suprint_rs is built on top of textwrap to avoid cutting words and termsize to get the terminal width.
///
/// # Note
/// If the termsize library fail to get terminal width, a default width of 80 width will be set as it is commonly used in most terminals.

pub fn suprint<T: AsRef<str>>(string: T) {
    let formated_string = string.as_ref();
    let cols = termsize::get().map(|size| size.cols).unwrap_or(80);
    let width: usize = cols as usize;
    let lines = wrap(formated_string, width);
    for line in lines {
        println!("{}", line);
    }
}

/// Returns a vector of strings, each representing a line of the wrapped text.
pub fn suprint_return<T: AsRef<str>>(string: T) -> Vec<String> {
    let formated_string = string.as_ref();
    let cols = termsize::get().map(|size| size.cols).unwrap_or(80);
    let width: usize = cols as usize;
    let lines = wrap(formated_string, width).into_iter().map(|s| s.to_string()).collect();
    lines
}

#[cfg(test)]
mod tests {
    use super::*;
    use colored::Colorize;

    #[test]
    fn test_suprint() {
        let text = "Lorem ipsum dolor sit amet, consectetur adipiscing elit. Maecenas sit amet arcu est. Etiam posuere arcu quis fermentum imperdiet. In malesuada, dolor id aliquam eleifend, orci ipsum mattis sem, quis mollis velit nibh sit amet metus. Nulla condimentum eros vitae purus cursus, vel rutrum massa porta. Pellentesque in suscipit nibh. Pellentesque habitant morbi tristique senectus et netus et malesuada fames ac turpis egestas. Praesent id ipsum sem. Donec sem odio, mattis ut porta at, cursus non ex. Nulla facilisi. Nunc nec sem eget orci bibendum varius. Vivamus nec aliquam metus. Integer ac nunc mollis, faucibus mauris efficitur, blandit nisi. Nam tincidunt lectus at sapien ultrices imperdiet. Vestibulum vestibulum, neque a ultricies vestibulum, felis augue porta ipsum, non tristique ipsum ante a magna.";
        suprint(format!("{}", text));
    }

    #[test]
    fn test_suprint_return() {
        let text = "Lorem ipsum dolor sit amet, consectetur adipiscing elit. Maecenas sit amet arcu est. Etiam posuere arcu quis fermentum imperdiet. In malesuada, dolor id aliquam eleifend, orci ipsum mattis sem, quis mollis velit nibh sit amet metus. Nulla condimentum eros vitae purus cursus, vel rutrum massa porta. Pellentesque in suscipit nibh. Pellentesque habitant morbi tristique senectus et netus et malesuada fames ac turpis egestas. Praesent id ipsum sem. Donec sem odio, mattis ut porta at, cursus non ex. Nulla facilisi. Nunc nec sem eget orci bibendum varius. Vivamus nec aliquam metus. Integer ac nunc mollis, faucibus mauris efficitur, blandit nisi. Nam tincidunt lectus at sapien ultrices imperdiet. Vestibulum vestibulum, neque a ultricies vestibulum, felis augue porta ipsum, non tristique ipsum ante a magna.";
        let lines = suprint_return(text);
        for i in 0..lines.len() {
            let usize_i: usize = i as usize;
            println!("{}", lines[usize_i].truecolor(183, 65, 14));
        }
    }
}
