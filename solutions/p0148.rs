// 148. Sort List
// Idea: Merge adjacent sorted runs by relinking nodes, doubling the run width after each pass.
// Time: O(n log n). Space: O(1).
// Rust focus: In cut, as_mut borrows the next box and ? returns None if the link is empty.

impl Solution {
    pub fn sort_list(head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
        type Link = Option<Box<ListNode>>;
        fn cut(run: &mut Link, width: usize) -> Link {
            let mut tail = run;
            for _ in 0..width {
                tail = &mut tail.as_mut()?.next;
            }
            tail.take()
        }
        let mut sorted = head;
        let mut width = 1;
        loop {
            let mut rest = sorted.take();
            let mut tail = &mut sorted;
            let mut runs = 0;
            while rest.is_some() {
                runs += 1;
                let mut left = rest.take();
                let mut right = cut(&mut left, width);
                rest = cut(&mut right, width);
                while left.is_some() || right.is_some() {
                    let first = match (&left, &right) {
                        (Some(a), Some(b)) => a.val <= b.val,
                        _ => left.is_some(),
                    };
                    let source = if first { &mut left } else { &mut right };
                    let mut item = source.take().unwrap();
                    *source = item.next.take();
                    *tail = Some(item);
                    tail = &mut tail.as_mut().unwrap().next;
                }
            }
            if runs <= 1 {
                return sorted;
            }
            width *= 2;
        }
    }
}
