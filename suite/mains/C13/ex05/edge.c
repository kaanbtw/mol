#include "ft_btree.h"
#include <stdio.h>
#include <stdlib.h>
__attribute__((unused)) static t_btree *mk(void *it, t_btree *l, t_btree *r){ t_btree *n = malloc(sizeof(*n)); n->item = it; n->left = l; n->right = r; return n; }
__attribute__((unused)) static void free_tree(t_btree *n){ if (!n) return; free_tree(n->left); free_tree(n->right); free(n); }

void *btree_search_item(t_btree *root, void *data_ref, int (*cmpf)(void *, void *));
static int cmp(void *a, void *b){ return ((char *)a)[0] - ((char *)b)[0]; }
int main(void){
    printf("%d\n", btree_search_item(0, "a", cmp) == 0);
    t_btree *r = mk("m", mk("a", 0, 0), mk("z", 0, 0));
    printf("%d\n%d\n%d\n", btree_search_item(r, "a", cmp) == r->left->item, btree_search_item(r, "z", cmp) == r->right->item, btree_search_item(r, "q", cmp) == 0);
    free_tree(r);
    return 0;
}
