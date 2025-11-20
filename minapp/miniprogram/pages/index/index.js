import {
    requestWithRetry,
} from '../../utils/util'

Page({
    data: {
        search: '',
        selectCategoryId: 'all'
    },

    onLoad() {
        this.getCategory()
    },

    onShow() {
        this.setData({
            selectCategoryId: 'all'
        })
        this.getList()
    },

    async getCategory() {
        const category = await requestWithRetry('resource/category')
        this.setData({
            category: [{
                id: 'all',
                name: '全部'
            }, ...category]
        })
    },

    async getListByCategory(e) {
        const id = e.currentTarget.dataset.id
        this.setData({
            selectCategoryId: id
        })
        if (id == 'all') {
            this.getList()
            return
        }
        const {
            list
        } = await requestWithRetry('resource/list/category', {
            id
        })
        this.setData({
            list
        })
    },

    async getList() {
        const {
            list
        } = await requestWithRetry('resource/list')
        this.setData({
            list
        })
    },

    viewDetail(e) {
        const id = e.currentTarget.dataset.id
        const url = `/pages/resource/index?id=${id}`
        wx.navigateTo({
            url,
        })
    },

    input(e) {
        this.setData({
            search: e.detail.value
        })
    },

    reset() {
        this.setData({
            search: '',
            selectCategoryId: 'all'
        })
        this.getList()
    },

    async search() {
        const keyword = this.data.search
        if (!!!keyword.length) {
            return
        }
        const {
            list
        } = await requestWithRetry('resource/search', {
            keyword
        })
        this.setData({
            list
        })
    },

    onShareAppMessage: function () {

    },


    onShareTimeline() {}
})