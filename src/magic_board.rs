//OM

pub fn create_board(num: &i32) -> Result<Vec<Vec<i32>>, String> {
    if *num <= 2 {
        return Err(format!("num must be greater than 2, got {}", num));
    }
    let board = vec![vec![0; *num as usize]; *num as usize];
    Ok(board)
}

pub fn fill_board(num: &i32, board: &mut Vec<Vec<i32>>) {
    if num % 2 != 0 {
        odd_numbers(num, board);
    } else {
        if num % 4 == 0 {
            double_even(num, board);
        } else {
            singly_even(num, board);
        }
    }
}

// TURAGAGATI Algorithm
// {Turaga = Knight
// it fills the board using knights movement}
fn odd_numbers(num: &i32, board: &mut Vec<Vec<i32>>) {
    let mid: i32 = (*num) / 2;
    let end: i32 = (*num) * (*num);
    let mut row: usize = 0;
    let mut column: usize = mid as usize;
    let mut old_row: usize = 0;
    let mut old_col: usize = mid as usize;
    board[0][mid as usize] = 1;
    let mut i: i32 = 2;

    while i <= end {
        row = (row + 2) % (*num as usize);
        column = (column + 1) % (*num as usize);
        if board[row][column] != 0 {
            row = (old_row + 1) % (*num as usize);
            column = old_col;
        }
        old_row = row;
        old_col = column;
        board[row][column] = *(&i);
        i += 1;
    }
}

// SAMPUTAVIDHI Algorithm
// {chadaka = cover
// chadya = to be covered.}
fn double_even(num: &i32, board: &mut Vec<Vec<i32>>) {
    let n = *num as usize;
    let mid: usize = n / 2;

    let mut mulapankti = vec![0; n];
    let mut gunapankti = vec![0; n];
    let mut chadya = vec![vec![0; n]; n];
    let mut chadaka = vec![vec![0; n]; n];

    for i in 0..n {
        mulapankti[i] = (i + 1) as i32;
        gunapankti[i] = (i * n) as i32;
    }

    let mut col: usize = 0;
    while col < n {
        chadya[0][col] = mulapankti[mid - 1];
        chadya[0][col + 1] = mulapankti[mid];
        chadya[mid][col] = mulapankti[mid];
        chadya[mid][col + 1] = mulapankti[mid - 1];
        col += 2;
    }

    let mut row: usize = 0;
    while row < n {
        chadaka[row][0] = gunapankti[0];
        chadaka[row + 1][0] = gunapankti[n - 1];
        chadaka[row][mid] = gunapankti[n - 1];
        chadaka[row + 1][mid] = gunapankti[0];
        row += 2;
    }

    let mut i: usize = 1;
    while i < mid {
        let mut j: usize = 0;
        let g_start = i;
        let g_end = n - 1 - i;

        while j < n {
            chadya[i][j] = mulapankti[mid - 1 - i];
            chadya[i][j + 1] = mulapankti[mid + i];
            chadya[i + mid][j] = mulapankti[mid + i];
            chadya[i + mid][j + 1] = mulapankti[mid - 1 - i];

            chadaka[j][i] = gunapankti[g_start];
            chadaka[j + 1][i] = gunapankti[g_end];
            chadaka[j][i + mid] = gunapankti[g_end];
            chadaka[j + 1][i + mid] = gunapankti[g_start];

            j += 2;
        }
        i += 1;
    }

    for r in 0..n {
        for c in 0..n {
            board[r][c] = chadya[r][c] + chadaka[n - 1 - r][c];
        }
    }
}

fn swap(val1: &mut i32, val2: &mut i32) {
    let temp = *val1;
    *val1 = *val2;
    *val2 = temp;
}

fn swap_cells(ptr: &mut [Vec<i32>], ptr1: (usize, usize), ptr2: (usize, usize)) {
    let (r1, c1) = ptr1;
    let (r2, c2) = ptr2;

    if r1 == r2 {
        if c1 == c2 {
            return;
        }
        let (lo, hi) = if c1 < c2 { (c1, c2) } else { (c2, c1) };
        let (left, right) = ptr[r1].split_at_mut(hi);
        swap(&mut left[lo], &mut right[0]);
    } else if r1 < r2 {
        let (top, bottom) = ptr.split_at_mut(r2);
        swap(&mut top[r1][c1], &mut bottom[0][c2]);
    } else {
        let (top, bottom) = ptr.split_at_mut(r1);
        swap(&mut top[r2][c2], &mut bottom[0][c1]);
    }
}

// VISHAMAGARBHA SUTRA
// {Uses swapping method.}
fn singly_even(n: &i32, ptr: &mut Vec<Vec<i32>>) {
    let n = *n;
    let mut num = 1;
    let shlishta = (n / 2) - 2;
    let mut pita;

    for rows in 0..n {
        for cols in 0..n {
            ptr[rows as usize][cols as usize] = num;
            num += 1;
        }
    }

    let mut ptr1: (usize, usize);
    let mut ptr2: (usize, usize);

    // for main diagonal
    for i in 0..(n / 2) {
        ptr1 = (i as usize, i as usize);
        ptr2 = ((n - 1 - i) as usize, (n - 1 - i) as usize);
        swap_cells(ptr, ptr1, ptr2);
    }

    // for another diagonal
    for i in 0..(n / 2) {
        ptr1 = (i as usize, (n - 1 - i) as usize);
        ptr2 = ((n - 1 - i) as usize, i as usize);
        swap_cells(ptr, ptr1, ptr2);
    }

    ptr1 = (((n / 2) - 1) as usize, (n - 1) as usize);
    ptr2 = ((n / 2) as usize, (n - 1) as usize);
    swap_cells(ptr, ptr1, ptr2);

    let mut flag = 0;
    let mut k = 1;
    pita = shlishta - 1;

    while pita != 0 {
        if flag == 0 {
            ptr1 = (((n / 2) - 1) as usize, k as usize);
            ptr2 = ((n / 2) as usize, k as usize);
            swap_cells(ptr, ptr1, ptr2);
            pita -= 1;
            flag = 1;
        } else {
            ptr1 = (((n / 2) - 1) as usize, (n - 1 - k) as usize);
            ptr2 = ((n / 2) as usize, (n - 1 - k) as usize);
            swap_cells(ptr, ptr1, ptr2);
            pita -= 1;
            flag = 0;
            k += 1;
        }
    }

    // row exchange
    let mut i = 0;
    while i < ((n / 2) - 1) {
        let mut count = shlishta;
        let mut column = i;

        while count != 0 {
            if (i + column + 1) != (n - 1) {
                ptr1 = (i as usize, (column + 1) as usize);
                ptr2 = ((n - 1 - i) as usize, (column + 1) as usize);
                swap_cells(ptr, ptr1, ptr2);
                column += 1;
                count -= 1;
            } else {
                column += 1;
            }
        }
        i += 1;
    }

    // column exchange
    let mut columnsum;
    let sum = (n * ((n * n) + 1)) / 2;
    let mut shortage;
    let mut fill;

    i = 0;
    while i < (n / 2) {
        pita = shlishta;
        columnsum = 0;

        for j in 0..n {
            columnsum += ptr[j as usize][i as usize];
        }

        shortage = sum - columnsum;
        fill = shortage / shlishta;

        for row in 0..n {
            if (row != i) && (row != (n - 1 - i)) {
                ptr1 = (row as usize, i as usize);
                ptr2 = (row as usize, (n - 1 - i) as usize);

                if ptr[ptr2.0][ptr2.1] - ptr[ptr1.0][ptr1.1] == fill {
                    swap_cells(ptr, ptr1, ptr2);
                    pita -= 1;
                } else if pita > 1 {
                    ptr1 = (row as usize, i as usize);
                    ptr2 = ((n - 1 - row) as usize, (n - 1 - i) as usize);

                    if ptr[ptr2.0][ptr2.1] - ptr[ptr1.0][ptr1.1] == fill {
                        swap_cells(ptr, ptr1, ptr2);

                        ptr1 = ((n - 1 - row) as usize, i as usize);
                        ptr2 = (row as usize, (n - 1 - i) as usize);
                        swap_cells(ptr, ptr1, ptr2);

                        pita -= 2;
                    }
                }
            }

            if pita == 0 {
                break;
            }
        }
        i += 1;
    }
}

pub fn print_board(board: &Vec<Vec<i32>>) {
    println!("The Generated Board is:");
    for i in board {
        print!("\n");
        for j in i {
            print!("{}\t", j);
        }
    }
    print!("\n");
}

pub fn is_magic(num: &i32, board: &Vec<Vec<i32>>) -> bool {
    let target = (*num) * (((*num) * (*num)) + 1) / 2;
    let mut row_sum;
    let mut col_sum;
    let mut diag1_sum = 0;
    let mut diag2_sum = 0;
    for i in 0..(*num) {
        row_sum = 0;
        col_sum = 0;
        diag1_sum += board[i as usize][i as usize];
        diag2_sum += board[i as usize][((*num) - 1 - i) as usize];
        for j in 0..(*num) {
            row_sum += board[i as usize][j as usize];
            col_sum += board[j as usize][i as usize];
        }
        if row_sum != target || col_sum != target {
            return false;
        }
    }
    if diag1_sum != target || diag2_sum != target {
        return false;
    }
    true
}
