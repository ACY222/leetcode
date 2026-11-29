// @leet start
impl Solution {
    pub fn find_error_nums(nums: Vec<i32>) -> Vec<i32> {
        let n = nums.len();
        let mut sum = (1 + n) * n / 2;
        let mut occurred = vec![false; n];

        let mut error_num1 = 0;

        for num in nums {
            let num = num as usize;
            if occurred[num - 1] == false {
                occurred[num - 1] = true;
            } else {
                error_num1 = num as i32;
            }

            sum -= num;
        }

        vec![error_num1, error_num1 + sum as i32]

    }
}
// @leet end
