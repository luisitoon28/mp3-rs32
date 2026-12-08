use std::fs;
use std::io;
use std::io::Write;
use std::path::{Path, PathBuf};
use rodio;

const MUSIC_FILE: &str = "music";

struct AudioPlayer {
    _stream: rodio::MixerDeviceSink, // tiene que vivir mientras suene el audio
    player: rodio::Player,
}

fn main() {
    let playlists = read_dir(MUSIC_FILE);
    let playlist_selected = select_playlist(&playlists);

    let songs = read_dir(&playlist_selected);
    let song_selected = select_playlist(&songs);

    println!("Canción elegida: {}", song_selected.display());
}

fn read_dir<P: AsRef<Path>>(path: P) -> Vec<PathBuf> 
{   
    let mut list = Vec::new();
    if let Ok(dir) = fs::read_dir(path) {
        for playlists in dir{
            list.push(playlists.expect("Failed").path());
        }
    }
    return list;
}

fn select_playlist(list: &Vec<PathBuf>) -> PathBuf {
    let mut selected: usize= 0;
    let list_size: usize = list.len() - 1;
    
    let mut usr_entry: String = String::new();
    loop {
        print_playlists(list, selected);
        
        usr_entry.clear();
        io::stdin().read_line(&mut usr_entry).expect("Failed");

        match usr_entry.trim() {
            "w" => {
                if selected == 0 {
                selected = list_size;
                }
                else {
                    selected = selected - 1;
                }
            }

            "s" => {
                if selected == list_size {
                selected = 0;
                }
                else {
                    selected = selected + 1;
                }
            }

            "q" => break,

            "" => break,


            _ => continue,
        }
        print!("{}", usr_entry);
    }
    return list[selected].clone();
}

fn clear()
{
    print!("\x1b[2J\x1b[1;1H");
}

fn print_playlists(list: &Vec<PathBuf>, selected: usize)
{
    let mut i: usize = 0;

    clear();
    for playlist in list {
        if i == selected {
            println!("\x1b[7m{}\x1b[0m", playlist.display());
        }
        else {
            println!("{}", playlist.display());
        }
        i = i +1;
    }
    io::stdout().flush().unwrap();
}