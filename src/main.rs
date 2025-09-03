use std::io;

const DIM_X : u8 = 7;
const DIM_Y : u8 = 6;
const TOTAL_DIM: usize= 42;
const col_bb : u64 = 0b000000100000010000001000000100000010000001;



const fn get_hor_bitmask() -> [u64; TOTAL_DIM]{
    let mut arr = [0; TOTAL_DIM];

    let mut counter_x = 0;
    let mut counter_y = 0;
    
    while counter_y < DIM_Y{
        while counter_x < DIM_X{
            let mut v : u64 = 0;

            let arr_idx = counter_y * DIM_X + counter_x;

            let mut counter_i = 0;
            while counter_i < 4{
                if counter_x + counter_i as u8 >= DIM_X{
                    v = 0;

                    break;
                }

                let arr_idx2 = arr_idx + counter_i;

                v |= 1 << arr_idx2;
                counter_i += 1;
            }
            

            arr[arr_idx as usize] = v;
            counter_x += 1;
        }
        counter_x = 0;
        counter_y += 1;
    }

    return arr;
}

const fn get_ver_bitmask() -> [u64; TOTAL_DIM]{
    let mut arr = [0; TOTAL_DIM];

    let mut counter_y = 0;
    
    while counter_y < DIM_Y{
        let mut counter_x = 0;
        while counter_x < DIM_X{
            let mut v : u64 = 0;

            let arr_idx = counter_y * DIM_X + counter_x;

            let mut counter_i = 0;
            while counter_i < 4{
                if counter_y + counter_i >= DIM_Y{
                    v = 0;

                    break;
                }

                let arr_idx2 = arr_idx + counter_i * DIM_X;

                v |= 1 << arr_idx2;
                counter_i += 1;
            }

            arr[arr_idx as usize] = v;
            counter_x += 1;
        }
        counter_y += 1;
    }

    return arr;
}

const fn get_diag_bitmask_r() -> [u64; TOTAL_DIM]{
    let mut arr = [0; TOTAL_DIM];

    let mut counter_y = 0;
    
    while counter_y < DIM_Y{
        let mut counter_x = 0;
        while counter_x < DIM_X{
            let mut v : u64 = 0;

            let arr_idx = counter_y * DIM_X + counter_x;

            let mut counter_i = 0;
            while counter_i < 4{
                if (counter_x + counter_i as u8 >= DIM_X) || (counter_y + counter_i >= DIM_Y){
                    v = 0;

                    break;
                }


                let arr_idx2 = arr_idx + counter_i + counter_i * DIM_X;

                v |= 1 << arr_idx2;
                counter_i += 1;
            }

            arr[arr_idx as usize] = v;
            counter_x += 1;
        }
        counter_y += 1;
    }

    return arr;
}

const fn get_diag_bitmask_l() -> [u64; TOTAL_DIM]{
    let mut arr = [0; TOTAL_DIM];

    let mut counter_y = 0;
    
    while counter_y < DIM_Y{
        let mut counter_x = 0;
        while counter_x < DIM_X{
            let mut v : u64 = 0;

            let arr_idx = counter_y * DIM_X + counter_x;

            let mut counter_i = 0;
            while counter_i < 4{
                if ((counter_x as i8 - counter_i as i8) < 0) || (counter_y + counter_i >= DIM_Y){
                    v = 0;

                    break;
                }


                let arr_idx2 = arr_idx - counter_i + counter_i * DIM_X;

                v |= 1 << arr_idx2;
                counter_i += 1;
            }

            arr[arr_idx as usize] = v;
            counter_x += 1;
        }
        counter_y += 1;
    }

    return arr;
}

const HOR_BITMASK:[u64; 42] = get_hor_bitmask();
const VER_BITMASK:[u64; 42] = get_ver_bitmask();
const DIAG_BITMASK_R:[u64; 42] = get_diag_bitmask_r();
const DIAG_BITMASK_L:[u64; 42] = get_diag_bitmask_l();

fn print_bb(bb: u64){
    for y in (0..DIM_Y).rev(){
        for x in 0..DIM_X{
            let check_bb = 1 << (y * DIM_X + x);

            if bb & check_bb != 0{
                print!("1");
            }

            else{
                print!("0");
            }
        }
        println!("");
    }
}

// turn 0-white 1-black
#[derive(Clone)]
struct CB{
    pub white_piece_bitboard: u64,
    pub black_piece_bitboard: u64,
    pub all_piece_bitboard: u64,
    pub turn: bool,
}

impl CB{
    pub fn new() -> Self{
        return CB{
            white_piece_bitboard: 0,
            black_piece_bitboard: 0,
            all_piece_bitboard: 0,
            turn: false,
        }
    }

    pub fn make_move(&mut self, spot: u8){
        for y in 0..DIM_Y{
            let check_bb = 1 << (y * DIM_X + spot);

            let value = self.all_piece_bitboard & check_bb;

            if value == 0{
                if !self.turn{
                    self.white_piece_bitboard |= check_bb;
                }
                else{
                    self.black_piece_bitboard |= check_bb;
                }

                self.all_piece_bitboard = self.white_piece_bitboard | self.black_piece_bitboard;
                self.turn = !self.turn;
                break;
            }
        }
    }

    pub fn get_moves(&self) -> Vec<u8>{
        let mut mv_vec = Vec::new();
        for x in 0..DIM_X{


            if (self.all_piece_bitboard & (col_bb << x)) >> x != col_bb{
                mv_vec.push(x);
            } 
        }

        return mv_vec;
    }

    pub fn show(&self){
        for y in (0..DIM_Y).rev(){
            for x in 0..DIM_X{
                let check_bb = 1 << (y * DIM_X + x);

                if self.white_piece_bitboard & check_bb != 0{
                    print!("X");
                }
                else if self.black_piece_bitboard & check_bb != 0{
                    print!("O");
                }

                else{
                    print!("_");
                }
            }
            println!("");
        }
        for i in 0..DIM_X{
            print!("{}", i);
        }
        println!("");
    }

    pub fn get_eval(&self) -> i16{
        if self.is_lost(){
            return -1000;
        }

        return 0;
    }

    pub fn is_lost(&self) -> bool{
        let side_bb;

        // want to check if opposite side won
        if self.turn{
            side_bb = self.white_piece_bitboard;
        }
        else{
            side_bb = self.black_piece_bitboard;
        }
        

        for y in 0..DIM_Y{
            for x in 0..DIM_X{
                let arr_idx = (y * DIM_X + x) as usize;

                let c1 = side_bb & HOR_BITMASK[arr_idx];
                if c1 == HOR_BITMASK[arr_idx] && HOR_BITMASK[arr_idx] != 0{
                    return true;
                }

                let c2 = side_bb & VER_BITMASK[arr_idx];
                if c2 == VER_BITMASK[arr_idx]  && VER_BITMASK[arr_idx] != 0{
                    return true;
                }

                let c3 = side_bb & DIAG_BITMASK_R[arr_idx];
                if c3 == DIAG_BITMASK_R[arr_idx] && DIAG_BITMASK_R[arr_idx] != 0{
                    return true;
                }

                let c4 = side_bb & DIAG_BITMASK_L[arr_idx];
                if c4 == DIAG_BITMASK_L[arr_idx] && DIAG_BITMASK_L[arr_idx] != 0{
                    return true;
                }
            }
        }

        return false;
    }
}

fn best_move(mut board: &mut CB, depth: u8) -> (u8, i16){
    let mvs = board.get_moves();

    let mut highest_score = -1000;
    let mut best_mv = 0;

    for mv in &mvs{
        let mut new_board = board.clone();

        new_board.make_move(*mv);

        let score = -minimax(&mut new_board, -10000, 10000, depth - 1, 1);

        if score > highest_score{
            best_mv = *mv;
            highest_score = score;
        }

        println!("considered move {}", mv);
    }

    return (best_mv, highest_score)
}

fn minimax(mut board: &mut CB, mut a: i16, mut b:i16, depth: u8, ply: u8) -> i16{

    if board.is_lost(){
        // board.show();
        // println!("");
        return -1000 + ply as i16;
    }

    if depth == 0{
        return 0;
    }

    let mvs = board.get_moves();

    let mut highest_score = -10000;

    for mv in &mvs{
        let mut new_board = board.clone();

        new_board.make_move(*mv);

        let score = -minimax(&mut new_board, -b, -a, depth - 1, ply + 1);

        if score > highest_score{
            highest_score = score;
            a = score;
        }

        if a > b{
            return highest_score;
        }
    }

    return highest_score;

}

fn play(cb: &mut CB){
    cb.show();
    while true{
        let mut input_string = String::new();

        io::stdin().read_line(&mut input_string)
            .expect("Failed to read line");
    
        let number: u8 = input_string.trim().parse()
            .expect("Invalid input: Please enter a whole number.");
    
        println!("");

        cb.make_move(number);

        if cb.is_lost(){
            println!("What a nerd");
            break;
        }
    
        let (best_mv, score) = best_move(cb, 9);
        cb.make_move(best_mv);
    
        cb.show();
        println!("{} {}", best_mv, score);

        
        if cb.is_lost(){
            println!("I coded this in 2h btw");
            break;
        }

    }
}

fn main() {
    let mut cb1 = CB::new();

    play(&mut cb1);

    // cb1.make_move(3);
    // cb1.make_move(0);
    // cb1.make_move(4);
    // cb1.make_move(0);


    // let (x, y) = best_move(&mut cb1, 8);
    // println!("{} {}", x, y)

    // println!("{}", cb1.is_win());
}
