// @leet start
impl Solution {
    pub fn sort_matrix(grid: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
        let n = grid.len();
        let mut grid = grid;
        let mut diagonals = vec![0; n];

        for i in 0..n {
            diagonals[i] = grid[i][i];
        }

        diagonals.sort_unstable_by(|a, b| b.cmp(a));
        for i in 0..n {
            grid[i][i] = diagonals[i];
        }

        for i in (1..n).rev() {
            let offset = n - i;

            // sort the top-right diagonals by increasing order
            for j in 0..i {
                diagonals[j] = grid[j][j + offset];
            }
            diagonals[..i].sort_unstable();
            for j in 0..i {
                grid[j][j + offset] = diagonals[j];
            }

            // sort the bottom-left diagonals by decreasing order
            for j in 0..i {
                diagonals[j] = grid[j + offset][j];
            }
            diagonals[..i].sort_unstable_by(|a, b| b.cmp(a));
            for j in 0..i {
                grid[j + offset][j] = diagonals[j];
            }
        }

        grid

    }
}
// @leet end
