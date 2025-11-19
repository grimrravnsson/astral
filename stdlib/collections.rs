// stdlib/collections.rs - Module Collections Complet
// Structures de données complètes

use crate::hash::Hash;
use std::collections as std_collections;

// ═══════════════════════════════════════════════════════════════════════════
// VEC - Vecteur dynamique
// ═══════════════════════════════════════════════════════════════════════════

pub struct Vec<T> {
    inner: std::vec::Vec<T>,
}

impl<T> Vec<T> {
    /// Crée un nouveau vecteur vide
    pub fn new() -> Self {
        Vec {
            inner: std::vec::Vec::new(),
        }
    }

    /// Crée un vecteur avec une capacité donnée
    pub fn with_capacity(capacity: usize) -> Self {
        Vec {
            inner: std::vec::Vec::with_capacity(capacity),
        }
    }

    /// Ajoute un élément à la fin
    pub fn push(&mut self, value: T) {
        self.inner.push(value);
    }

    /// Retire et retourne le dernier élément
    pub fn pop(&mut self) -> Option<T> {
        self.inner.pop()
    }

    /// Insère un élément à un index donné
    pub fn insert(&mut self, index: usize, element: T) {
        self.inner.insert(index, element);
    }

    /// Retire un élément à un index donné
    pub fn remove(&mut self, index: usize) -> T {
        self.inner.remove(index)
    }

    /// Retourne la longueur
    pub fn len(&self) -> usize {
        self.inner.len()
    }

    /// Vérifie si le vecteur est vide
    pub fn is_empty(&self) -> bool {
        self.inner.is_empty()
    }

    /// Retourne la capacité
    pub fn capacity(&self) -> usize {
        self.inner.capacity()
    }

    /// Réserve de la capacité additionnelle
    pub fn reserve(&mut self, additional: usize) {
        self.inner.reserve(additional);
    }

    /// Réduit la capacité au minimum nécessaire
    pub fn shrink_to_fit(&mut self) {
        self.inner.shrink_to_fit();
    }

    /// Vide le vecteur
    pub fn clear(&mut self) {
        self.inner.clear();
    }

    /// Retourne une référence à un élément
    pub fn get(&self, index: usize) -> Option<&T> {
        self.inner.get(index)
    }

    /// Retourne une référence mutable à un élément
    pub fn get_mut(&mut self, index: usize) -> Option<&mut T> {
        self.inner.get_mut(index)
    }

    /// Retourne le premier élément
    pub fn first(&self) -> Option<&T> {
        self.inner.first()
    }

    /// Retourne le dernier élément
    pub fn last(&self) -> Option<&T> {
        self.inner.last()
    }

    /// Retourne un itérateur
    pub fn iter(&self) -> impl Iterator<Item = &T> {
        self.inner.iter()
    }

    /// Retourne un itérateur mutable
    pub fn iter_mut(&mut self) -> impl Iterator<Item = &mut T> {
        self.inner.iter_mut()
    }

    /// Trie le vecteur
    pub fn sort(&mut self)
    where
        T: Ord,
    {
        self.inner.sort();
    }

    /// Trie le vecteur avec une fonction de comparaison
    pub fn sort_by<F>(&mut self, compare: F)
    where
        F: FnMut(&T, &T) -> std::cmp::Ordering,
    {
        self.inner.sort_by(compare);
    }

    /// Inverse l'ordre des éléments
    pub fn reverse(&mut self) {
        self.inner.reverse();
    }

    /// Déduplique les éléments consécutifs
    pub fn dedup(&mut self)
    where
        T: PartialEq,
    {
        self.inner.dedup();
    }

    /// Convertit en slice
    pub fn as_slice(&self) -> &[T] {
        self.inner.as_slice()
    }

    /// Étend le vecteur avec un itérateur
    pub fn extend<I>(&mut self, iter: I)
    where
        I: IntoIterator<Item = T>,
    {
        self.inner.extend(iter);
    }
}

impl<T: Clone> Vec<T> {
    /// Redimensionne le vecteur
    pub fn resize(&mut self, new_len: usize, value: T) {
        self.inner.resize(new_len, value);
    }
}

impl<T> Default for Vec<T> {
    fn default() -> Self {
        Self::new()
    }
}

// ═══════════════════════════════════════════════════════════════════════════
// HASHMAP - Table de hachage
// ═══════════════════════════════════════════════════════════════════════════

pub struct HashMap<K, V> {
    inner: std_collections::HashMap<K, V>,
}

impl<K, V> HashMap<K, V>
where
    K: Eq + std::hash::Hash,
{
    /// Crée une nouvelle HashMap
    pub fn new() -> Self {
        HashMap {
            inner: std_collections::HashMap::new(),
        }
    }

    /// Crée une HashMap avec une capacité donnée
    pub fn with_capacity(capacity: usize) -> Self {
        HashMap {
            inner: std_collections::HashMap::with_capacity(capacity),
        }
    }

    /// Insère une paire clé-valeur
    pub fn insert(&mut self, key: K, value: V) -> Option<V> {
        self.inner.insert(key, value)
    }

    /// Récupère une valeur par clé
    pub fn get(&self, key: &K) -> Option<&V> {
        self.inner.get(key)
    }

    /// Récupère une valeur mutable par clé
    pub fn get_mut(&mut self, key: &K) -> Option<&mut V> {
        self.inner.get_mut(key)
    }

    /// Vérifie si une clé existe
    pub fn contains_key(&self, key: &K) -> bool {
        self.inner.contains_key(key)
    }

    /// Retire une clé
    pub fn remove(&mut self, key: &K) -> Option<V> {
        self.inner.remove(key)
    }

    /// Retourne la longueur
    pub fn len(&self) -> usize {
        self.inner.len()
    }

    /// Vérifie si vide
    pub fn is_empty(&self) -> bool {
        self.inner.is_empty()
    }

    /// Vide la HashMap
    pub fn clear(&mut self) {
        self.inner.clear();
    }

    /// Itérateur sur les clés
    pub fn keys(&self) -> impl Iterator<Item = &K> {
        self.inner.keys()
    }

    /// Itérateur sur les valeurs
    pub fn values(&self) -> impl Iterator<Item = &V> {
        self.inner.values()
    }

    /// Itérateur sur les paires clé-valeur
    pub fn iter(&self) -> impl Iterator<Item = (&K, &V)> {
        self.inner.iter()
    }

    /// Itérateur mutable sur les paires
    pub fn iter_mut(&mut self) -> impl Iterator<Item = (&K, &mut V)> {
        self.inner.iter_mut()
    }

    /// Retient seulement les éléments qui satisfont le prédicat
    pub fn retain<F>(&mut self, f: F)
    where
        F: FnMut(&K, &mut V) -> bool,
    {
        self.inner.retain(f);
    }
}

impl<K, V> Default for HashMap<K, V>
where
    K: Eq + std::hash::Hash,
{
    fn default() -> Self {
        Self::new()
    }
}

// ═══════════════════════════════════════════════════════════════════════════
// HASHSET - Ensemble
// ═══════════════════════════════════════════════════════════════════════════

pub struct HashSet<T> {
    inner: std_collections::HashSet<T>,
}

impl<T> HashSet<T>
where
    T: Eq + std::hash::Hash,
{
    /// Crée un nouveau HashSet
    pub fn new() -> Self {
        HashSet {
            inner: std_collections::HashSet::new(),
        }
    }

    /// Crée un HashSet avec une capacité donnée
    pub fn with_capacity(capacity: usize) -> Self {
        HashSet {
            inner: std_collections::HashSet::with_capacity(capacity),
        }
    }

    /// Insère une valeur
    pub fn insert(&mut self, value: T) -> bool {
        self.inner.insert(value)
    }

    /// Vérifie si une valeur existe
    pub fn contains(&self, value: &T) -> bool {
        self.inner.contains(value)
    }

    /// Retire une valeur
    pub fn remove(&mut self, value: &T) -> bool {
        self.inner.remove(value)
    }

    /// Retourne la longueur
    pub fn len(&self) -> usize {
        self.inner.len()
    }

    /// Vérifie si vide
    pub fn is_empty(&self) -> bool {
        self.inner.is_empty()
    }

    /// Vide le HashSet
    pub fn clear(&mut self) {
        self.inner.clear();
    }

    /// Itérateur sur les valeurs
    pub fn iter(&self) -> impl Iterator<Item = &T> {
        self.inner.iter()
    }

    /// Union de deux ensembles
    pub fn union<'a>(&'a self, other: &'a HashSet<T>) -> impl Iterator<Item = &'a T> {
        self.inner.union(&other.inner)
    }

    /// Intersection de deux ensembles
    pub fn intersection<'a>(&'a self, other: &'a HashSet<T>) -> impl Iterator<Item = &'a T> {
        self.inner.intersection(&other.inner)
    }

    /// Différence de deux ensembles
    pub fn difference<'a>(&'a self, other: &'a HashSet<T>) -> impl Iterator<Item = &'a T> {
        self.inner.difference(&other.inner)
    }

    /// Différence symétrique
    pub fn symmetric_difference<'a>(&'a self, other: &'a HashSet<T>) -> impl Iterator<Item = &'a T> {
        self.inner.symmetric_difference(&other.inner)
    }

    /// Vérifie si c'est un sous-ensemble
    pub fn is_subset(&self, other: &HashSet<T>) -> bool {
        self.inner.is_subset(&other.inner)
    }

    /// Vérifie si c'est un sur-ensemble
    pub fn is_superset(&self, other: &HashSet<T>) -> bool {
        self.inner.is_superset(&other.inner)
    }

    /// Vérifie si les ensembles sont disjoints
    pub fn is_disjoint(&self, other: &HashSet<T>) -> bool {
        self.inner.is_disjoint(&other.inner)
    }
}

impl<T> Default for HashSet<T>
where
    T: Eq + std::hash::Hash,
{
    fn default() -> Self {
        Self::new()
    }
}

// ═══════════════════════════════════════════════════════════════════════════
// LINKEDLIST - Liste chaînée
// ═══════════════════════════════════════════════════════════════════════════

pub struct LinkedList<T> {
    inner: std_collections::LinkedList<T>,
}

impl<T> LinkedList<T> {
    pub fn new() -> Self {
        LinkedList {
            inner: std_collections::LinkedList::new(),
        }
    }

    pub fn push_front(&mut self, value: T) {
        self.inner.push_front(value);
    }

    pub fn push_back(&mut self, value: T) {
        self.inner.push_back(value);
    }

    pub fn pop_front(&mut self) -> Option<T> {
        self.inner.pop_front()
    }

    pub fn pop_back(&mut self) -> Option<T> {
        self.inner.pop_back()
    }

    pub fn front(&self) -> Option<&T> {
        self.inner.front()
    }

    pub fn back(&self) -> Option<&T> {
        self.inner.back()
    }

    pub fn len(&self) -> usize {
        self.inner.len()
    }

    pub fn is_empty(&self) -> bool {
        self.inner.is_empty()
    }

    pub fn clear(&mut self) {
        self.inner.clear();
    }

    pub fn iter(&self) -> impl Iterator<Item = &T> {
        self.inner.iter()
    }
}

// ═══════════════════════════════════════════════════════════════════════════
// BTREEMAP - Arbre B équilibré (clés triées)
// ═══════════════════════════════════════════════════════════════════════════

pub struct BTreeMap<K, V> {
    inner: std_collections::BTreeMap<K, V>,
}

impl<K: Ord, V> BTreeMap<K, V> {
    pub fn new() -> Self {
        BTreeMap {
            inner: std_collections::BTreeMap::new(),
        }
    }

    pub fn insert(&mut self, key: K, value: V) -> Option<V> {
        self.inner.insert(key, value)
    }

    pub fn get(&self, key: &K) -> Option<&V> {
        self.inner.get(key)
    }

    pub fn remove(&mut self, key: &K) -> Option<V> {
        self.inner.remove(key)
    }

    pub fn len(&self) -> usize {
        self.inner.len()
    }

    pub fn is_empty(&self) -> bool {
        self.inner.is_empty()
    }

    pub fn clear(&mut self) {
        self.inner.clear();
    }

    pub fn iter(&self) -> impl Iterator<Item = (&K, &V)> {
        self.inner.iter()
    }

    pub fn keys(&self) -> impl Iterator<Item = &K> {
        self.inner.keys()
    }

    pub fn values(&self) -> impl Iterator<Item = &V> {
        self.inner.values()
    }
}

// ═══════════════════════════════════════════════════════════════════════════
// BTREESET - Ensemble trié
// ═══════════════════════════════════════════════════════════════════════════

pub struct BTreeSet<T> {
    inner: std_collections::BTreeSet<T>,
}

impl<T: Ord> BTreeSet<T> {
    pub fn new() -> Self {
        BTreeSet {
            inner: std_collections::BTreeSet::new(),
        }
    }

    pub fn insert(&mut self, value: T) -> bool {
        self.inner.insert(value)
    }

    pub fn contains(&self, value: &T) -> bool {
        self.inner.contains(value)
    }

    pub fn remove(&mut self, value: &T) -> bool {
        self.inner.remove(value)
    }

    pub fn len(&self) -> usize {
        self.inner.len()
    }

    pub fn is_empty(&self) -> bool {
        self.inner.is_empty()
    }

    pub fn clear(&mut self) {
        self.inner.clear();
    }

    pub fn iter(&self) -> impl Iterator<Item = &T> {
        self.inner.iter()
    }
}

// ═══════════════════════════════════════════════════════════════════════════
// VECDEQUE - Deque (double-ended queue)
// ═══════════════════════════════════════════════════════════════════════════

pub struct VecDeque<T> {
    inner: std_collections::VecDeque<T>,
}

impl<T> VecDeque<T> {
    pub fn new() -> Self {
        VecDeque {
            inner: std_collections::VecDeque::new(),
        }
    }

    pub fn with_capacity(capacity: usize) -> Self {
        VecDeque {
            inner: std_collections::VecDeque::with_capacity(capacity),
        }
    }

    pub fn push_front(&mut self, value: T) {
        self.inner.push_front(value);
    }

    pub fn push_back(&mut self, value: T) {
        self.inner.push_back(value);
    }

    pub fn pop_front(&mut self) -> Option<T> {
        self.inner.pop_front()
    }

    pub fn pop_back(&mut self) -> Option<T> {
        self.inner.pop_back()
    }

    pub fn front(&self) -> Option<&T> {
        self.inner.front()
    }

    pub fn back(&self) -> Option<&T> {
        self.inner.back()
    }

    pub fn len(&self) -> usize {
        self.inner.len()
    }

    pub fn is_empty(&self) -> bool {
        self.inner.is_empty()
    }

    pub fn clear(&mut self) {
        self.inner.clear();
    }

    pub fn get(&self, index: usize) -> Option<&T> {
        self.inner.get(index)
    }

    pub fn iter(&self) -> impl Iterator<Item = &T> {
        self.inner.iter()
    }
}

// ═══════════════════════════════════════════════════════════════════════════
// BINARYHEAP - Tas binaire (file de priorité)
// ═══════════════════════════════════════════════════════════════════════════

pub struct BinaryHeap<T: Ord> {
    inner: std_collections::BinaryHeap<T>,
}

impl<T: Ord> BinaryHeap<T> {
    pub fn new() -> Self {
        BinaryHeap {
            inner: std_collections::BinaryHeap::new(),
        }
    }

    pub fn with_capacity(capacity: usize) -> Self {
        BinaryHeap {
            inner: std_collections::BinaryHeap::with_capacity(capacity),
        }
    }

    pub fn push(&mut self, value: T) {
        self.inner.push(value);
    }

    pub fn pop(&mut self) -> Option<T> {
        self.inner.pop()
    }

    pub fn peek(&self) -> Option<&T> {
        self.inner.peek()
    }

    pub fn len(&self) -> usize {
        self.inner.len()
    }

    pub fn is_empty(&self) -> bool {
        self.inner.is_empty()
    }

    pub fn clear(&mut self) {
        self.inner.clear();
    }

    pub fn iter(&self) -> impl Iterator<Item = &T> {
        self.inner.iter()
    }
}

// ═══════════════════════════════════════════════════════════════════════════
// TESTS
// ═══════════════════════════════════════════════════════════════════════════

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_vec() {
        let mut vec = Vec::new();
        vec.push(1);
        vec.push(2);
        vec.push(3);
        assert_eq!(vec.len(), 3);
        assert_eq!(vec.pop(), Some(3));
        assert_eq!(vec.len(), 2);
    }

    #[test]
    fn test_hashmap() {
        let mut map = HashMap::new();
        map.insert("a", 1);
        map.insert("b", 2);
        assert_eq!(map.get(&"a"), Some(&1));
        assert_eq!(map.len(), 2);
    }

    #[test]
    fn test_hashset() {
        let mut set = HashSet::new();
        assert!(set.insert(1));
        assert!(!set.insert(1));
        assert!(set.contains(&1));
        assert_eq!(set.len(), 1);
    }
}
