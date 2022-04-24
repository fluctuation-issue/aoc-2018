use core::ptr::NonNull;

pub struct CircularLinkedList<T> {
	current: Option<NonNull<CircularLinkedListNode<T>>>,
	len: usize,
}

struct CircularLinkedListNode<T> {
	element: T,
	next: *mut CircularLinkedListNode<T>,
	previous: *mut CircularLinkedListNode<T>,
}

impl<T> Default for CircularLinkedList<T> {
	fn default() -> Self {
		Self::new()
	}
}

impl<T> CircularLinkedListNode<T> {
	fn new(element: T) -> Self {
		Self {
			element,
			next: std::ptr::null_mut(),
			previous: std::ptr::null_mut(),
		}
	}
}

impl<T> CircularLinkedList<T> {
	pub fn new() -> Self {
		Self {
			current: None,
			len: 0,
		}
	}

	#[inline]
	pub fn len(&self) -> usize {
		self.len
	}

	#[inline]
	pub fn is_empty(&self) -> bool {
		self.current.is_none()
	}

	pub fn push(&mut self, element: T) {
		self.push_node(Box::new(CircularLinkedListNode::new(element)));
	}

	#[inline]
	fn push_node(&mut self, mut node: Box<CircularLinkedListNode<T>>) {
		match self.current {
			None => {
				let pointer = Box::leak(node).into();
				self.current = Some(pointer);
				unsafe {
					(*pointer.as_ptr()).next = pointer.as_ptr();
					(*pointer.as_ptr()).previous = pointer.as_ptr();
				}
				self.len = 1;
			}
			Some(current_before_insertion) => {
				let next_before_insertion =
					unsafe { Box::from_raw((*current_before_insertion.as_ptr()).next) };
				node.previous = current_before_insertion.as_ptr();
				node.next = Box::leak(next_before_insertion);
				self.current = Some(Box::leak(node).into());

				unsafe {
					let inserted = self.current.unwrap().as_ptr();
					let next_before_insertion = (*current_before_insertion.as_ptr()).next;

					(*next_before_insertion).previous = inserted;
					(*current_before_insertion.as_ptr()).next = inserted;
				}
				self.len += 1;
			}
		}
	}

	pub fn pop_current(&mut self) -> Option<T> {
		match self.current {
			None => None,
			Some(current) => {
				self.len -= 1;
				if self.len == 0 {
					let unlinked_node = unsafe { Box::from_raw(current.as_ptr()) };
					self.current = None;
					Some(unlinked_node.element)
				} else {
					unsafe {
						let previous = (*current.as_ptr()).previous;
						let next = (*current.as_ptr()).next;

						(*previous).next = next;
						(*next).previous = previous;
						let unlinked_node = Box::from_raw(current.as_ptr());
						self.current = std::ptr::NonNull::new(previous);
						Some(unlinked_node.element)
					}
				}
			}
		}
	}

	pub fn get_current(&self) -> Option<&T> {
		self.current
			.map(|node| unsafe { &(*node.as_ptr()).element })
	}

	pub fn move_right(&mut self) {
		match self.current {
			None => (),
			Some(current) => unsafe {
				let new_current = (*current.as_ptr()).next;
				self.current = std::ptr::NonNull::new(new_current);
			},
		}
	}

	pub fn move_right_by(&mut self, amount: i32) {
		match amount {
			amount if amount < 0 => self.move_left_by(-amount),
			0 => (),
			amount => {
				let amount = amount as usize % self.len;
				for _ in 0..amount {
					self.move_right();
				}
			}
		}
	}

	pub fn move_left(&mut self) {
		match self.current {
			None => (),
			Some(current) => unsafe {
				let new_current = (*current.as_ptr()).previous;
				self.current = std::ptr::NonNull::new(new_current);
			},
		}
	}

	pub fn move_left_by(&mut self, amount: i32) {
		match amount {
			amount if amount < 0 => self.move_right_by(-amount),
			0 => (),
			amount => {
				let amount = amount as usize % self.len;
				for _ in 0..amount {
					self.move_left();
				}
			}
		}
	}
}

impl<T: std::fmt::Debug> std::fmt::Debug for CircularLinkedList<T> {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		if self.is_empty() {
			write!(f, "CircularBuffer {{}}")
		} else {
			let mut values = Vec::with_capacity(self.len);
			unsafe {
				let mut current = self.current.unwrap().as_ptr();
				for _ in 0..self.len {
					values.push(&((*current).element));
					current = (*current).next;
				}
			}
			let values = values
				.into_iter()
				.map(|value| format!("{:?}", value))
				.collect::<Vec<String>>();
			write!(f, "CircularBuffer {{{}}}", values.join(","))
		}
	}
}

#[cfg(test)]
mod tests {
	use super::CircularLinkedList;

	#[test]
	fn test_new_is_empty() {
		let list = CircularLinkedList::<u32>::new();
		assert!(list.is_empty());
		assert_eq!(list.len(), 0);
	}

	#[test]
	fn test_new_get_returns_none() {
		let list = CircularLinkedList::<u32>::new();
		assert_eq!(list.get_current(), None);
	}

	#[test]
	fn test_is_not_empty_after_one_push() {
		let mut list = CircularLinkedList::new();
		list.push(0);
		assert!(!list.is_empty());
		assert_eq!(list.len(), 1);
		assert_eq!(list.get_current(), Some(&0));
	}

	#[test]
	fn test_is_not_empty_after_two_pushes() {
		let mut list = CircularLinkedList::new();
		list.push(0);
		list.push(1);
		assert!(!list.is_empty());
		assert_eq!(list.get_current(), Some(&1));
		assert_eq!(list.len(), 2);
	}

	#[test]
	fn test_is_not_empty_after_two_pushes_to_pops() {
		let mut list = CircularLinkedList::new();
		list.push(0);
		list.push(1);
		assert_eq!(list.pop_current(), Some(1));
		assert_eq!(list.get_current(), Some(&0));
		assert_eq!(list.pop_current(), Some(0));
		assert_eq!(list.get_current(), None);
		assert_eq!(list.len(), 0);
		assert!(list.is_empty());

		let mut list = CircularLinkedList::new();
		list.push(0);
		assert_eq!(list.pop_current(), Some(0));
		list.push(1);
		assert_eq!(list.pop_current(), Some(1));
		assert_eq!(list.get_current(), None);
		assert_eq!(list.len(), 0);
		assert!(list.is_empty());
	}

	#[test]
	fn test_pop_returns_none_if_list_is_empty() {
		let mut list = CircularLinkedList::<u32>::new();
		assert_eq!(list.pop_current(), None);
	}

	#[test]
	fn move_right_empty_list() {
		let mut list = CircularLinkedList::<u32>::new();
		list.move_right();
		assert_eq!(list.get_current(), None);
		list.move_right();
		assert_eq!(list.get_current(), None);
	}

	#[test]
	fn move_right_single_element_list() {
		let mut list = CircularLinkedList::<u32>::new();
		list.push(12);
		list.move_right();
		assert_eq!(list.get_current(), Some(&12));
		list.move_right();
		assert_eq!(list.get_current(), Some(&12));
	}

	#[test]
	fn test_move_right() {
		let mut list = CircularLinkedList::<u32>::new();
		list.push(12);
		list.push(14);
		list.push(8);
		list.move_right();
		assert_eq!(list.get_current(), Some(&12));
		list.move_right();
		assert_eq!(list.get_current(), Some(&14));
		list.move_right();
		assert_eq!(list.get_current(), Some(&8));
		list.move_right();
		assert_eq!(list.get_current(), Some(&12));
		list.move_right();
		assert_eq!(list.get_current(), Some(&14));
		list.move_right();
		assert_eq!(list.get_current(), Some(&8));
		assert_eq!(list.len(), 3);
	}

	#[test]
	fn move_left_empty_list() {
		let mut list = CircularLinkedList::<u32>::new();
		list.move_left();
		assert_eq!(list.get_current(), None);
		list.move_left();
		assert_eq!(list.get_current(), None);
	}

	#[test]
	fn move_left_single_element_list() {
		let mut list = CircularLinkedList::<u32>::new();
		list.push(12);
		list.move_left();
		assert_eq!(list.get_current(), Some(&12));
		list.move_left();
		assert_eq!(list.get_current(), Some(&12));
	}

	#[test]
	fn test_move_left() {
		let mut list = CircularLinkedList::<u32>::new();
		list.push(12);
		list.push(14);
		list.push(8);
		assert_eq!(list.get_current(), Some(&8));
		list.move_left();
		assert_eq!(list.get_current(), Some(&14));
		list.move_left();
		assert_eq!(list.get_current(), Some(&12));
		list.move_left();
		assert_eq!(list.get_current(), Some(&8));
		list.move_left();
		assert_eq!(list.get_current(), Some(&14));
		list.move_left();
		assert_eq!(list.get_current(), Some(&12));
		list.move_left();
		assert_eq!(list.get_current(), Some(&8));
		assert_eq!(list.len(), 3);
	}

	#[test]
	fn test_move_left_by() {
		let mut list = CircularLinkedList::<u32>::new();
		list.push(12);
		list.push(14);
		list.push(8);
		assert_eq!(list.get_current(), Some(&8));
		list.move_left_by(7);
		assert_eq!(list.get_current(), Some(&14));
		list.push(1);
		assert_eq!(list.get_current(), Some(&1));
		list.move_right();
		assert_eq!(list.get_current(), Some(&8));
		list.move_right();
		assert_eq!(list.get_current(), Some(&12));
		list.move_right();
		assert_eq!(list.get_current(), Some(&14));
		list.move_left_by(0);
		assert_eq!(list.get_current(), Some(&14));
		list.move_left_by(-2);
		assert_eq!(list.get_current(), Some(&8));
	}
}
