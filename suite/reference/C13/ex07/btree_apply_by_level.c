#include "ft_btree.h"
void btree_apply_by_level(t_btree *root, void (*applyf)(void *item, int current_level, int is_first_elem))
{
    t_btree *queue[256];
    int level[256];
    int head;
    int tail;
    int current;
    if (!root)
        return ;
    head = 0;
    tail = 0;
    current = -1;
    queue[tail] = root;
    level[tail] = 0;
    tail++;
    while (head < tail)
    {
        t_btree *node;
        int lv;
        int first;
        node = queue[head];
        lv = level[head];
        head++;
        first = lv != current;
        current = lv;
        applyf(node->item, lv, first);
        if (node->left && tail < 256)
        {
            queue[tail] = node->left;
            level[tail] = lv + 1;
            tail++;
        }
        if (node->right && tail < 256)
        {
            queue[tail] = node->right;
            level[tail] = lv + 1;
            tail++;
        }
    }
}
