use crate::prelude::*;
use std::str::FromStr;

#[derive(Eq, PartialEq, Hash, Clone, Copy, Debug)]
pub enum GameDirection {
    // Planar Cardinal
    North,
    East,
    South,
    West,
    // Planar Ordinal
    NorthEast,
    SouthEast,
    SouthWest,
    NorthWest,
    // Vertical Axis
    Up,
    Down,
}

pub trait Direction: Eq + Hash + Clone {
    fn opposite(&self) -> Self {
        self.flip() // Backward compatibility helper if needed
    }
    // Defining it explicitly keeps TopoMap running independently
    fn flip(&self) -> Self; 
}

impl Direction for GameDirection {
    fn flip(&self) -> Self {
        match self {
            Self::North => Self::South,
            Self::South => Self::North,
            Self::East => Self::West,
            Self::West => Self::East,
            
            Self::NorthEast => Self::SouthWest,
            Self::SouthWest => Self::NorthEast,
            Self::SouthEast => Self::NorthWest,
            Self::NorthWest => Self::SouthEast,
            
            Self::Up => Self::Down,
            Self::Down => Self::Up,
        }
    }
}

/// Allows direct parsing from the standard text commands found in text-based adventures.
impl FromStr for GameDirection {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_lowercase().as_str() {
            "north" => Ok(Self::North),
            "south" => Ok(Self::South),
            "east" => Ok(Self::East),
            "west" => Ok(Self::West),
            "northeast" => Ok(Self::NorthEast),
            "southeast" => Ok(Self::SouthEast),
            "southwest" => Ok(Self::SouthWest),
            "northwest" => Ok(Self::NorthWest),
            "up" => Ok(Self::Up),
            "down" => Ok(Self::Down),
            _ => Err(format!("Unknown map direction: {}", s)),
        }
    }
}

impl GameDirection {
    /// Returns an owned iterator that yields only the 2D planar directions
    /// in standard clockwise order (Starting North).
    pub fn planar_clockwise_iter() -> std::vec::IntoIter<Self> {
        vec![
            Self::North,
            Self::NorthEast,
            Self::East,
            Self::SouthEast,
            Self::South,
            Self::SouthWest,
            Self::West,
            Self::NorthWest,
        ]
        .into_iter()
    }

    /// Returns a full iterator yielding all 10 directions supported by the system.
    pub fn all_directions_iter() -> std::vec::IntoIter<Self> {
        vec![
            Self::North, Self::NorthEast, Self::East, Self::SouthEast,
            Self::South, Self::SouthWest, Self::West, Self::NorthWest,
            Self::Up, Self::Down
        ]
        .into_iter()
    }

    /// Converts standard string formats into command strings compatible with terminal logs.
    pub fn to_command_str(&self) -> &'static str {
        match self {
            Self::North => "north",
            Self::South => "south",
            Self::East => "east",
            Self::West => "west",
            Self::NorthEast => "northeast",
            Self::SouthEast => "southeast",
            Self::SouthWest => "southwest",
            Self::NorthWest => "northwest",
            Self::Up => "up",
            Self::Down => "down",
        }
    }
}

/// A generalised Topological Map structure for MUDs and non-Euclidean layouts.
pub struct TopoMap<ID, D, F, I>
where
    ID: Eq + Hash + Clone,
    D: Direction,
{
    pub rooms: HashMap<ID, Room<ID, D, F, I>>,
    pub name_to_ids: HashMap<String, Vec<ID>>,
    pub incomplete: HashSet<(ID, D)>,
    pub next_id: ID,
    id_generator: Box<dyn FnMut() -> ID>,
}

impl<ID, D, F, I> TopoMap<ID, D, F, I>
where
    ID: Eq + Hash + Clone,
    D: Direction,
    F: PartialEq + Eq,
    I: PartialEq + Eq + Clone,
{
    /// Creates a new topological map using a custom state-tracking ID generator.
    /// Creates a new, empty `TopoMap` with a state-tracking unique identifier generator.
    ///
    /// Because a topological map decouples nodes from physical geometric coordinates, every newly 
    /// discovered room requires a unique identifier (`ID`) generated at insertion time. This constructor 
    /// accepts an initial `ID` and a state-capturing closure (`FnMut`) to lazily mint subsequent tokens.
    ///
    /// # Type Parameters
    /// * `ID` - The type used as a unique identifier for rooms (e.g., `u32`, `String`, `Uuid`).
    /// * `D` - Your direction provider type implementing the `Direction` trait.
    /// * `F` - Custom metadata representing layout or interactive game features.
    ///
    /// # Examples
    ///
    /// ### Using a high-performance `u32` sequential counter (Recommended for simple maps)
    /// ```rust, ignore
    /// // Start tracking room counts from 0
    /// let mut counter = 0u32;
    /// 
    /// // The closure captures `counter` by value via `move`, owning the state mutation.
    /// let id_generator = move || {
    ///     counter += 1;
    ///     counter
    /// };
    ///
    /// // Initialise the map starting at ID 0
    /// let mut map: TopoMap<u32, MyDirection, MyFeature> = TopoMap::new(0u32, id_generator);
    /// ```
    ///
    /// ### Using random UUID strings or structs (Recommended for persistent MUD servers)
    /// ```rust, ignore
    /// use uuid::Uuid;
    ///
    /// // If your ID type doesn't depend on an accumulating loop counter, 
    /// // the closure can simply instantiate new distinct identifiers on each call.
    /// let id_generator = || Uuid::new_v4();
    ///
    /// // Initialise the map with a freshly minted initial root UUID
    /// let mut map: TopoMap<Uuid, MyDirection, MyFeature> = TopoMap::new(Uuid::new_v4(), id_generator);
    /// ```
    pub fn new<G>(initial_id: ID, id_generator: G) -> Self
    where
        G: FnMut() -> ID + 'static,
    {
        Self {
            rooms: HashMap::new(),
            name_to_ids: HashMap::new(),
            incomplete: HashSet::new(),
            next_id: initial_id,
            id_generator: Box::new(id_generator),
        }
    }

    /// Helper to advance the internal ID tracker to the next available token
    fn advance_id(&mut self) {
        self.next_id = (self.id_generator)();
    }

    /// Finds the closest room containing the target feature using BFS.
    /// Returns both the target room's ID and an owned iterator of directions to reach it.
    pub fn find_closest_feature(&self, start_id: &ID, target_feature: F) -> Option<(ID, std::vec::IntoIter<D>)> {
        let mut queue = VecDeque::new();
        queue.push_back((start_id.clone(), Vec::new()));

        let mut visited = HashSet::new();
        visited.insert(start_id.clone());

        while let Some((current_id, path)) = queue.pop_front() {
            if let Some(room) = self.rooms.get(&current_id) {
                if room.feature == target_feature {
                    return Some((current_id, path.into_iter()));
                }

                for (direction, target_opt) in &room.connections {
                    if let Some(next_room_id) = target_opt {
                        if !visited.contains(next_room_id) {
                            visited.insert(next_room_id.clone());
                            
                            let mut next_path = path.clone();
                            next_path.push(direction.clone());
                            
                            queue.push_back((next_room_id.clone(), next_path));
                        }
                    }
                }
            }
        }

        None
    }

    /// Finds the path to the closest room containing the target feature, 
    /// ignoring items specified in the skip list.
    pub fn find_closest_feature_filtered<P>(
        &self, 
        start_id: &ID, 
        target_feature: F,
        mut predicate: P
    ) -> Option<(ID, std::vec::IntoIter<D>)> 
    where
        P: FnMut(&I) -> bool
    {
        let mut queue = VecDeque::new();
        queue.push_back((start_id.clone(), Vec::new()));

        let mut visited = HashSet::new();
        visited.insert(start_id.clone());

        while let Some((current_id, path)) = queue.pop_front() {
            if let Some(room) = self.rooms.get(&current_id) {
                if room.feature == target_feature {
                    if predicate(&room.items) {
                        return Some((current_id, path.into_iter()));
                    }
                }

                for (direction, target_opt) in &room.connections {
                    if let Some(next_room_id) = target_opt {
                        if !visited.contains(next_room_id) {
                            visited.insert(next_room_id.clone());
                            
                            let mut next_path = path.clone();
                            next_path.push(direction.clone());
                            
                            queue.push_back((next_room_id.clone(), next_path));
                        }
                    }
                }
            }
        }

        None
    }

    /// Finds the path to the closest unexplored edge (frontier) from your current room.
    /// Fast-paths immediate doors, otherwise falls back to a BFS.
    pub fn find_closest_incomplete(&self, start_id: &ID) -> Option<(ID, D, std::vec::IntoIter<D>)> {
        let current_room = self.rooms.get(start_id)?;

        // Fast path: check immediate connections first
        for (direction, target_opt) in &current_room.connections {
            if target_opt.is_none() && self.incomplete.contains(&(start_id.clone(), direction.clone())) {
                return Some((start_id.clone(), direction.clone(), Vec::new().into_iter()));
            }
        }

        // Slow path: fallback to BFS across the graph
        let mut queue = VecDeque::new();
        queue.push_back((start_id.clone(), Vec::new()));

        let mut visited = HashSet::new();
        visited.insert(start_id.clone());

        while let Some((current_id, path)) = queue.pop_front() {
            if let Some(room) = self.rooms.get(&current_id) {
                for (direction, target_opt) in &room.connections {
                    if target_opt.is_none() && self.incomplete.contains(&(current_id.clone(), direction.clone())) {
                        return Some((current_id, direction.clone(), path.into_iter()));
                    }
                }

                for (direction, target_opt) in &room.connections {
                    if let Some(next_room_id) = target_opt {
                        if !visited.contains(next_room_id) {
                            visited.insert(next_room_id.clone());
                            
                            let mut next_path = path.clone();
                            next_path.push(direction.clone());
                            
                            queue.push_back((next_room_id.clone(), next_path));
                        }
                    }
                }
            }
        }

        None
    }

    /// Seeds the graph with the very first root room of the game.
    /// Returns the ID assigned to the starting room.
    pub fn init_root_room(
        &mut self,
        name: String,
        feature: F,
        initial_items: I,
        exits: Vec<D>,
    ) -> ID {
        // If the map is already seeded, just return the first ID
        if let Some(existing_ids) = self.name_to_ids.get(&name) {
            if let Some(first_id) = existing_ids.first() {
                return first_id.clone();
            }
        }

        self.insert_new_room(name, feature, initial_items, exits)
    }

    /// Registers a brand new room into the graph.
    /// Returns the newly assigned ID.
    pub fn insert_new_room(&mut self, name: String, feature: F, items: I, exits: Vec<D>) -> ID {
        let current_id = self.next_id.clone();

        // Track the room name contextually
        self.name_to_ids.entry(name.clone()).or_default().push(current_id.clone());

        // Track unexplored exits
        let mut connections = HashMap::new();
        for direction in exits {
            connections.insert(direction.clone(), None);
            self.incomplete.insert((current_id.clone(), direction));
        }

        let room = Room { name, feature, items, connections };
        self.rooms.insert(current_id.clone(), room);

        // Consume the current ID and generate the next upcoming ID
        self.advance_id();

        current_id
    }

    /// Links two rooms together unidirectionally or bidirectionally.
    pub fn link_rooms(&mut self, from_id: &ID, to_id: &ID, direction: D, bidirectional: bool) {
        self.incomplete.remove(&(from_id.clone(), direction.clone()));

        if let Some(room) = self.rooms.get_mut(from_id) {
            room.connections.insert(direction.clone(), Some(to_id.clone()));
        }

        if bidirectional {
            let opp = direction.opposite();
            self.incomplete.remove(&(to_id.clone(), opp.clone()));
            if let Some(room) = self.rooms.get_mut(to_id) {
                room.connections.insert(opp, Some(from_id.clone()));
            }
        }
    }

    /// Looks along a continuous path in a single direction up to a given maximum distance.
    /// Traverses the graph by following the specified direction from room to room. 
    /// Returns an owned iterator yielding references to the discovered rooms in order. 
    /// The traversal stops early if it encounters an unexplored door or a dead end.
    pub fn look(&self, start_id: &ID, direction: D, max_distance: usize) -> std::vec::IntoIter<&Room<ID, D, F, I>> {
        let mut results = Vec::with_capacity(max_distance);
        let mut current_id = start_id.clone();

        for _ in 0..max_distance {
            if let Some(room) = self.rooms.get(&current_id) {
                if let Some(Some(next_room_id)) = room.connections.get(&direction) {
                    if let Some(next_room) = self.rooms.get(next_room_id) {
                        results.push(next_room);
                        current_id = next_room_id.clone();
                        continue;
                    }
                }
            }

            break;
        }

        results.into_iter()
    }

    /// Moves through the map. Automatically updates the graph structure, 
    /// discovers new rooms, and handles topological identity checks if a cycle is hit.
    pub fn move_step(
        &mut self,
        from_id: &ID,
        direction_taken: D,
        landed_name: String,
        landed_feature: F,
        get_initial_items: impl FnOnce() -> I,
        landed_exits: Vec<D>,
    ) -> ID {
        // Standard movement: If the door was already explored, just transition the bot
        if let Some(room) = self.rooms.get(from_id) {
            if let Some(Some(known_target_id)) = room.connections.get(&direction_taken) {
                return known_target_id.clone();
            }
        }

        // Exploration: The door was unexplored (`None`). We must resolve the destination.
        let mut resolved_id = None;

        if let Some(candidates) = self.name_to_ids.get(&landed_name) {
            let mut valid_matches = Vec::new();

            for candidate_id in candidates {
                // Perform a local graph distance validation check between from_id and candidate_id.
                // We check if the candidate is reachable within a very tight step radius (e.g., matching the loop size).
                if let Some(path_len) = self.topological_distance(from_id, candidate_id, 6) {
                    // Also verify the candidate's doors are compatible with the direction we just arrived from
                    if let Some(candidate_room) = self.rooms.get(candidate_id) {
                        if candidate_room.connections.contains_key(&direction_taken.opposite()) {
                            valid_matches.push((candidate_id.clone(), path_len));
                        }
                    }
                }
            }

            // If exactly one existing room fits our neighborhood topology context, that's our match!
            if valid_matches.len() == 1 {
                resolved_id = Some(valid_matches[0].0.clone());
            }
        }

        // If 0 matches were found, this is an entirely new room instance
        let target_id = resolved_id.unwrap_or_else(|| {
            let initial_items = get_initial_items();
            self.insert_new_room(landed_name, landed_feature, initial_items, landed_exits)
        });

        // Establish the new bidirectional handshake and update frontier tracking
        self.link_rooms(from_id, &target_id, direction_taken, true);

        target_id
    }

    /// Computes the shortest path from a starting room to a target room using BFS.
    /// Returns an owned iterator over the directional steps `D` if a path exists.
    pub fn path_to_target(&self, start_id: &ID, target_id: &ID) -> Option<std::vec::IntoIter<D>> {
        if start_id == target_id {
            return Some(Vec::new().into_iter());
        }

        let mut queue = VecDeque::new();
        queue.push_back((start_id.clone(), Vec::new()));

        let mut visited = HashSet::new();
        visited.insert(start_id.clone());

        while let Some((current_id, path)) = queue.pop_front() {
            if &current_id == target_id {
                return Some(path.into_iter());
            }

            if let Some(room) = self.rooms.get(&current_id) {
                for (direction, target) in &room.connections {
                    if let Some(next_room_id) = target {
                        if !visited.contains(next_room_id) {
                            visited.insert(next_room_id.clone());
                            
                            let mut next_path = path.clone();
                            next_path.push(direction.clone());
                            
                            queue.push_back((next_room_id.clone(), next_path));
                        }
                    }
                }
            }
        }

        None
    }

    /// Looks at the room details exactly 1 space away in a given direction.
    /// Returns a reference to the neighboring `Room` if a connected room exists 
    /// and has been fully explored. Returns `None` if the door is unopened or leads nowhere.
    pub fn peek(&self, start_id: &ID, direction: D) -> Option<&Room<ID, D, F, I>> {
        let current_room = self.rooms.get(start_id)?;
        let next_room_id = current_room.connections.get(&direction)?.as_ref()?;
        self.rooms.get(next_room_id)
    }

    // /// Checks if a specific room contains an item.
    // pub fn room_has_item(&self, room_id: &ID, item: &I) -> bool {
    //     self.rooms.get(room_id)
    //         .map(|r| &r.items == item)
    //         .unwrap_or(false)
    // }

    /// Helper that performs an expanding BFS out to a maximum depth to find the
    /// shortest topological path length between two specific rooms.
    fn topological_distance(&self, start: &ID, target: &ID, max_depth: usize) -> Option<usize> {
        let mut queue = VecDeque::new();
        queue.push_back((start.clone(), 0));

        let mut visited = HashSet::new();
        visited.insert(start.clone());

        while let Some((current_id, depth)) = queue.pop_front() {
            if &current_id == target {
                return Some(depth);
            }
            if depth >= max_depth {
                continue;
            }

            if let Some(room) = self.rooms.get(&current_id) {
                for (_, next_id_opt) in &room.connections {
                    if let Some(next_id) = next_id_opt {
                        if !visited.contains(next_id) {
                            visited.insert(next_id.clone());
                            queue.push_back((next_id.clone(), depth + 1));
                        }
                    }
                }
            }
        }
        None
    }

    /// Updates the feature/metadata of a specific room.
    /// Returns `true` if the room existed and was updated successfully.
    pub fn update_feature(&mut self, room_id: &ID, new_feature: F) -> bool {
        if let Some(room) = self.rooms.get_mut(room_id) {
            room.feature = new_feature;
            true
        } else {
            false
        }
    }

    /// Provides mutable access to a specific room inside the map via a closure callback.
    ///
    /// This method is useful when you need to make multi-field mutations or complex internal 
    /// changes to a room node without pulling it out of the `TopoMap` graph management structure.
    ///
    /// # Returns
    /// * `true` if the room exists and the callback was successfully run.
    /// * `false` if the `room_id` could not be found in the map graph.
    ///
    /// # Example
    ///
    /// ```rust, ignore
    /// // Imagine your IntCode bot encounters a dynamic event in a room,
    /// // requiring you to change its layout and features simultaneously.
    /// let current_room_id = 42u32;
    ///
    /// let update_success = map.update_room_with(&current_room_id, |room| {
    ///     // Update the room's puzzle feature
    ///     room.feature = Feature::Empty;
    ///     
    ///     // Dynamically lock or seal an existing exit door (e.g., North)
    ///     room.connections.remove(&MyDirection::North);
    /// });
    /// 
    /// if update_success {
    ///     println!("Room state successfully mutated inside the graph.");
    /// }
    /// ```
    pub fn update_room_with<C>(&mut self, room_id: &ID, mut callback: C) -> bool
    where
        C: FnMut(&mut Room<ID, D, F, I>),
    {
        if let Some(room) = self.rooms.get_mut(room_id) {
            callback(room);
            true
        } else {
            false
        }
    }
}

/// Generalised room. Feature enums should be defined externally.
#[derive(Debug)]
pub struct Room<ID, D, F, I> {
    pub name: String,
    pub feature: F,
    pub items: I,
    pub connections: HashMap<D, Option<ID>>,
}

impl<ID, D, F, I> Room<ID, D, F, I> 
where
    D: Eq + std::hash::Hash + Clone,
{
    /// Creates a new Room with its structural features and sets its exits to unexplored.
    pub fn new(name: String, feature: F, items: I, exits: &[D]) -> Self {
        let mut connections = HashMap::new();
        for direction in exits {
            connections.insert(direction.clone(), None);
        }
        
        Self {
            name,
            feature,
            items,
            connections,
        }
    }

    /// Extracts all registered door directions from this room's connection map.
    /// Returns them as a flat vector of direction tokens.
    pub fn get_exits(&self) -> Vec<D> {
        self.connections.keys().cloned().collect()
    }
}
